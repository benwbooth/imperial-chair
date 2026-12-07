import AcornKit
import ImperialClient
import Foundation
import Observation

/// The Imperial section's state for SwiftUI. All the work (sign-in, the
/// live connection, actions) is imperial-client's, in Rust; this only holds
/// what it last said and forwards taps.
@MainActor
@Observable
public final class ImperialModel {
    public static let defaultServer = "https://imperial.benwbooth-nixos.duckdns.org"

    var serverURL: String {
        didSet { UserDefaults.standard.set(serverURL, forKey: "imperial.server") }
    }
    private(set) var client: ImperialClient
    var snapshot: AppSnapshot?
    var link: LinkState = .connecting
    var auth: AuthStatus?
    /// Shown under the controls; cleared after a few seconds.
    var message: String?
    var busy = false

    @ObservationIgnored private var listener: Listener?
    @ObservationIgnored private var messageTask: Task<Void, Never>?

    init() {
        let url = UserDefaults.standard.string(forKey: "imperial.server") ?? Self.defaultServer
        serverURL = url
        client = ImperialClient(baseUrl: url, dataDir: Self.dataDir())
        snapshot = client.lastSnapshot()
    }

    static func dataDir() -> String {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
        let dir = base.appendingPathComponent("Imperial", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.path
    }

    var status: ChairStatus? { snapshot?.status }
    var readOnly: Bool { snapshot?.readOnly ?? true }
    var chairConnected: Bool {
        guard let c = snapshot?.connection else { return false }
        return c == .connected || c == .demo
    }
    var signedIn: Bool { auth.map { !$0.authEnabled || $0.authenticated } ?? false }

    // MARK: lifecycle

    /// Check the session, then follow the live state.
    func start() async {
        do {
            auth = try await client.authStatus()
            if signedIn { startLive() }
        } catch {
            link = .offline(message: error.localizedDescription, retrySecs: 0)
        }
    }

    func startLive() {
        let l = Listener(model: self)
        listener = l
        client.startLive(listener: l)
    }

    func stop() { client.stopLive() }

    func changeServer(_ url: String) {
        client.stopLive()
        serverURL = url.trimmingCharacters(in: .whitespacesAndNewlines)
        client = ImperialClient(baseUrl: serverURL, dataDir: Self.dataDir())
        snapshot = nil
        auth = nil
        Task { await start() }
    }

    func signIn(username: String, password: String) async -> String? {
        busy = true
        defer { busy = false }
        do {
            try await client.signIn(username: username, password: password)
            auth = try await client.authStatus()
            startLive()
            return nil
        } catch {
            return error.localizedDescription
        }
    }

    func signOut() async {
        try? await client.signOut()
        auth = AuthStatus(authEnabled: true, authenticated: false, username: nil)
        snapshot = nil
    }

    // MARK: actions

    func command(_ c: ChairCommand) {
        Task {
            do { try await client.command(command: c) } catch { show(error) }
        }
    }

    func send(_ a: ClientAction) {
        Task {
            do { try await client.send(action: a) } catch { show(error) }
        }
    }

    func show(_ error: Error) { flash(error.localizedDescription) }

    func flash(_ text: String) {
        message = text
        messageTask?.cancel()
        messageTask = Task {
            try? await Task.sleep(for: .seconds(5))
            if !Task.isCancelled { message = nil }
        }
    }

    // MARK: live updates (from Rust's thread)

    final class Listener: ImperialListener, @unchecked Sendable {
        weak var model: ImperialModel?
        init(model: ImperialModel) { self.model = model }
        func onSnapshot(snapshot: AppSnapshot) {
            Task { @MainActor [weak model] in model?.snapshot = snapshot }
        }
        func onLink(state: LinkState) {
            Task { @MainActor [weak model] in
                guard let model else { return }
                model.link = state
                if case .signInNeeded = state {
                    model.auth = AuthStatus(authEnabled: true, authenticated: false, username: nil)
                }
            }
        }
    }
}
