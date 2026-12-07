import AcornKit
import ImperialClient
import SwiftUI

/// The Imperial section: sign in, then the chair's screens.
public struct ImperialView: View {
    @State private var model = ImperialModel()
    @Environment(\.subApp) private var subApp

    public init() {}

    public var body: some View {
        Group {
            if model.auth == nil && model.snapshot == nil {
                NavigationStack {
                    ProgressView("Connecting to the chair…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)

                }
            } else if !model.signedIn {
                NavigationStack { ImperialSignIn() }
            } else {
                ImperialMain()
            }
        }
        .environment(model)
        .task { await model.start() }
        .onChange(of: subApp?.isActive ?? true) { _, active in
            // Live updates only while Imperial is on screen (like a separate
            // app that iOS suspends in the background).
            if active, model.signedIn { model.startLive() }
            if !active { model.stop() }
        }
    }
}

struct ImperialSignIn: View {
    @Environment(ImperialModel.self) private var model
    @State private var username = ""
    @State private var password = ""
    @State private var error: String?
    @State private var server = ""

    var body: some View {
        Form {
            Section {
                TextField("Username", text: $username)
                    .textContentType(.username)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                SecureField("Password", text: $password)
                    .textContentType(.password)
                    .onSubmit(submit)
            } header: {
                Text("Sign in to the chair's server")
            } footer: {
                if let error { Text(error).foregroundStyle(.red) }
            }
            Section {
                Button(action: submit) {
                    Group {
                        if model.busy { ProgressView().tint(.white) } else { Text("Sign In").bold() }
                    }
                    .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.large)
                .disabled(username.isEmpty || password.isEmpty || model.busy)
                .listRowBackground(Color.clear)
                .listRowInsets(EdgeInsets())
            }
            Section {
                TextField("Server", text: $server)
                    .keyboardType(.URL)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .onSubmit { model.changeServer(server) }
            } header: {
                Text("Server")
            } footer: {
                Text("imperial-server's address. Away from home, connect the VPN first.")
            }
        }
        .navigationTitle("Imperial")

        .onAppear { server = model.serverURL }
    }

    private func submit() {
        Task { error = await model.signIn(username: username, password: password) }
    }
}

/// The signed-in screens, as the web app's tabs.
struct ImperialMain: View {
    @Environment(ImperialModel.self) private var model
    @State private var page: Page = .home

    enum Page: String, CaseIterable, Identifiable {
        case home = "Home", manual = "Manual", programs = "Programs", routines = "Routines", chair = "Chair"
        var id: String { rawValue }
    }

    var body: some View {
        NavigationStack {
            Group {
                switch page {
                case .home: ImperialHome()
                case .manual: ImperialManual()
                case .programs: ImperialPrograms()
                case .routines: ImperialRoutines()
                case .chair: ImperialChair()
                }
            }
            .safeAreaInset(edge: .top, spacing: 0) {
                VStack(spacing: 0) {
                    Picker("Page", selection: $page) {
                        ForEach(Page.allCases) { Text($0.rawValue).tag($0) }
                    }
                    .pickerStyle(.segmented)
                    .padding(.horizontal)
                    .padding(.bottom, 8)
                    LinkBar()
                }
                .background(.bar)
            }
            .overlay(alignment: .bottom) {
                if let message = model.message {
                    Text(message)
                        .font(.subheadline)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 10)
                        .background(.thickMaterial, in: .capsule)
                        .padding(.bottom, 12)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                        .onTapGesture { model.message = nil }
                }
            }
            .animation(.snappy, value: model.message)
            .navigationTitle("Imperial")
            .navigationBarTitleDisplayMode(.inline)

            .onAcornRoute { r in
                // acorn://imperial/<home|manual|programs|routines|chair>
                if let p = Page.allCases.first(where: { $0.rawValue.lowercased() == r.lowercased() }) { page = p }
            }
        }
    }
}

/// Server link and chair link, when something isn't right.
struct LinkBar: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let (text, color): (String?, Color) = {
            switch model.link {
            case .connecting: return ("Connecting to the server…", .secondary)
            case .offline(let message, let retry): return ("Offline: \(message)" + (retry > 0 ? " · retrying in \(retry) s" : ""), .orange)
            case .signInNeeded: return ("Sign in again", .red)
            case .live:
                guard let s = model.snapshot else { return (nil, .clear) }
                switch s.connection {
                case .connected, .demo: return (nil, .clear)
                case .scanning: return ("Looking for the chair…", .secondary)
                case .connecting: return ("Connecting to the chair…", .secondary)
                case .disconnected: return ("The server isn't connected to the chair" + (s.lastError.map { ": \($0)" } ?? ""), .orange)
                }
            }
        }()
        if let text {
            Text(text)
                .font(.caption)
                .foregroundStyle(color)
                .lineLimit(2)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal)
                .padding(.bottom, 6)
        }
    }
}
