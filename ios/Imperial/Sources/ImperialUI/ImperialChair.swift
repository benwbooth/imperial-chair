import AcornKit
import ImperialClient
import SwiftUI

/// The chair's connection, hardware, sensors and the server account.
struct ImperialChair: View {
    @Environment(ImperialModel.self) private var model
    @State private var manualAddress = ""
    @State private var showPassword = false

    var body: some View {
        let snap = model.snapshot
        List {
            Section("Bluetooth") {
                LabeledContent("Chair", value: chairState)
                if let name = snap?.connectedDeviceName { LabeledContent("Name", value: name) }
                if let addr = snap?.connectedAddress { LabeledContent("Address", value: addr) }
                if let q = snap?.linkQuality, model.chairConnected {
                    LabeledContent("Signal") {
                        HStack(spacing: 6) {
                            Image(systemName: "cellularbars", variableValue: Double(q.bars) / 4)
                            Text(q.label)
                            if let rtt = q.rttMs { Text("· \(rtt) ms").foregroundStyle(.secondary) }
                        }
                    }
                    LabeledContent("Replies", value: "\(q.packetSuccessPct)%")
                }
                if model.chairConnected {
                    Toggle(isOn: Binding(get: { !(snap?.readOnly ?? true) }, set: { model.send(.setReadOnly(readOnly: !$0)) })) {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Control the Chair")
                            Text("Off: the server only watches (read-only safety mode).").font(.caption).foregroundStyle(.secondary)
                        }
                    }
                    Button("Disconnect", role: .destructive) { model.send(.disconnect) }
                } else {
                    Button {
                        model.send(.scan)
                    } label: {
                        Label(snap?.connection == .scanning ? "Scanning…" : "Scan for the Chair", systemImage: "antenna.radiowaves.left.and.right")
                    }
                    ForEach(snap?.discoveredDevices ?? [], id: \.address) { d in
                        Button {
                            model.send(.connect(address: d.address))
                        } label: {
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(d.name.isEmpty ? "Unnamed" : d.name).foregroundStyle(.primary)
                                    Text(d.address).font(.caption.monospaced()).foregroundStyle(.secondary)
                                }
                                Spacer()
                                if d.isRtmsg { Text("Chair").font(.caption).foregroundStyle(Color.accentColor) }
                                if let rssi = d.rssi { Text("\(rssi) dBm").font(.caption).foregroundStyle(.secondary) }
                            }
                        }
                    }
                    HStack {
                        TextField("MAC address", text: $manualAddress)
                            .textInputAutocapitalization(.characters)
                            .autocorrectionDisabled()
                            .font(.body.monospaced())
                        Button("Connect") { model.send(.connect(address: manualAddress)) }
                            .disabled(manualAddress.count < 17)
                    }
                }
                if let err = snap?.lastError, !err.isEmpty {
                    Text(err).font(.caption).foregroundStyle(.red)
                }
            }

            if let s = snap?.status, model.chairConnected {
                Section("Safety Sensors") {
                    let p = s.pinch
                    let sensors: [(String, Bool)] = [
                        ("Back", p.back), ("Cabinet", p.cabinet), ("Left arm", p.leftHand), ("Right arm", p.rightHand),
                        ("Left leg angle", p.leftLegAngle), ("Right leg angle", p.rightLegAngle), ("Leg side", p.legSide),
                        ("Seat front", p.crotch), ("Foot bottom", p.footBottom), ("Leg rear", p.legBack), ("Leg middle", p.legMid),
                    ]
                    if !pinchTriggered(pinch: p) {
                        Label("All clear", systemImage: "checkmark.shield").foregroundStyle(.green)
                    }
                    ForEach(sensors.filter { $0.1 }, id: \.0) { name, _ in
                        Label(name, systemImage: "exclamationmark.triangle.fill").foregroundStyle(.red)
                    }
                }
            }

            Section("Hardware") {
                if let hw = snap?.hardwareInfo {
                    LabeledContent("Model", value: hw.model)
                    LabeledContent("Sub-model", value: hw.subModel)
                    LabeledContent("Region", value: hw.region)
                }
                ForEach(snap?.boardVersions ?? [], id: \.addr) { b in
                    LabeledContent(b.name, value: b.version)
                }
                ForEach(snap?.boardFirmware ?? [], id: \.addr) { f in
                    LabeledContent(f.name, value: "\(f.version) · \(f.model)")
                }
                Button("Ask Boards for Firmware Info") { model.send(.queryBoardFirmware) }
                    .disabled(!model.chairConnected)
            }

            Section {
                NavigationLink("Packet Log") { PacketLog() }
            }

            Section("Server") {
                LabeledContent("Address", value: model.serverURL)
                if let user = model.auth?.username { LabeledContent("Signed in as", value: user) }
                Button("Change Name or Password…") { showPassword = true }
                Button("Sign Out", role: .destructive) { Task { await model.signOut() } }
            }
        }
        .listStyle(.insetGrouped)
        .sheet(isPresented: $showPassword) { CredentialsSheet() }
    }

    private var chairState: String {
        switch model.snapshot?.connection {
        case .connected: return "Connected"
        case .demo: return "Demo"
        case .connecting: return "Connecting…"
        case .scanning: return "Scanning…"
        case .disconnected, .none: return "Not connected"
        }
    }
}

struct PacketLog: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        List(Array((model.snapshot?.recentPackets ?? []).reversed().enumerated()), id: \.offset) { _, p in
            VStack(alignment: .leading, spacing: 2) {
                HStack {
                    Text(p.direction).font(.caption.weight(.bold)).foregroundStyle(p.direction == "TX" ? Color.accentColor : .green)
                    Text(p.summary).font(.caption)
                }
                Text(p.hex).font(.caption2.monospaced()).foregroundStyle(.secondary).lineLimit(3)
            }
        }
        .navigationTitle("Packets")
    }
}

struct CredentialsSheet: View {
    @Environment(ImperialModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @State private var current = ""
    @State private var username = ""
    @State private var new1 = ""
    @State private var new2 = ""
    @State private var error: String?

    var body: some View {
        NavigationStack {
            Form {
                SecureField("Current password", text: $current).textContentType(.password)
                TextField("Username", text: $username).textInputAutocapitalization(.never).autocorrectionDisabled()
                Section {
                    SecureField("New password", text: $new1).textContentType(.newPassword)
                    SecureField("Repeat new password", text: $new2).textContentType(.newPassword)
                } footer: {
                    Text(error ?? "Leave blank to keep the current password.").foregroundStyle(error == nil ? Color.secondary : Color.red)
                }
            }
            .navigationTitle("Account")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        guard new1 == new2 else { error = "The new passwords don't match."; return }
                        Task {
                            do {
                                try await model.client.updateCredentials(currentPassword: current, newUsername: username, newPassword: new1.isEmpty ? nil : new1)
                                dismiss()
                            } catch { self.error = error.localizedDescription }
                        }
                    }
                    .disabled(current.isEmpty || username.isEmpty)
                }
            }
            .onAppear { username = model.auth?.username ?? "" }
        }
    }
}
