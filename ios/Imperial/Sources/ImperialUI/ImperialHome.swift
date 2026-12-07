import AcornKit
import ImperialClient
import SwiftUI

/// Home: what the chair is doing, power/pause/stop, recline, heat and comfort.
struct ImperialHome: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let s = model.status
        let locked = model.readOnly || !model.chairConnected
        List {
            ReadOnlyBanner()
            Section {
                NowPlaying()
                HStack(spacing: 10) {
                    Button {
                        model.command(.power(on: !(s?.poweredOn ?? false)))
                    } label: {
                        Label(s?.poweredOn == true ? "Power Off" : "Power On", systemImage: "power")
                            .frame(maxWidth: .infinity, minHeight: 34)
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(s?.poweredOn == true ? .gray : .green)
                    Button {
                        model.command(.pause(paused: !(s?.paused ?? false)))
                    } label: {
                        Label(s?.paused == true ? "Resume" : "Pause", systemImage: s?.paused == true ? "play.fill" : "pause.fill")
                            .frame(maxWidth: .infinity, minHeight: 34)
                    }
                    .buttonStyle(.bordered)
                    .disabled(s?.poweredOn != true)
                }
                .disabled(locked)
                Button(role: .destructive) {
                    model.send(.emergencyStop)
                } label: {
                    Label("Stop Everything", systemImage: "stop.fill")
                        .font(.headline)
                        .frame(maxWidth: .infinity, minHeight: 40)
                }
                .buttonStyle(.borderedProminent)
                .tint(.red)
                .disabled(!model.chairConnected)
                .accessibilityHint("Stops the massage, any routine and every motor")
            }

            if let pinch = s?.pinch, pinchTriggered(pinch: pinch) {
                Section {
                    Label("A pinch sensor is triggered: the chair stopped moving. Check that nothing is caught.", systemImage: "exclamationmark.triangle.fill")
                        .foregroundStyle(.red)
                }
            }

            Section("Recline") {
                ReclineGauges()
                HStack(spacing: 8) {
                    HoldButton(title: "Recline", systemImage: "arrow.down.right", disabled: locked,
                               press: { model.command(.actuator(axis: .backrest, direction: .downOrRetract)) },
                               release: { model.command(.actuator(axis: .backrest, direction: .stop)) })
                    HoldButton(title: "Upright", systemImage: "arrow.up.left", disabled: locked,
                               press: { model.command(.actuator(axis: .backrest, direction: .upOrExtend)) },
                               release: { model.command(.actuator(axis: .backrest, direction: .stop)) })
                }
                HStack(spacing: 8) {
                    HoldButton(title: "Legs Up", systemImage: "arrow.up", disabled: locked,
                               press: { model.command(.actuator(axis: .footrest, direction: .upOrExtend)) },
                               release: { model.command(.actuator(axis: .footrest, direction: .stop)) })
                    HoldButton(title: "Legs Down", systemImage: "arrow.down", disabled: locked,
                               press: { model.command(.actuator(axis: .footrest, direction: .downOrRetract)) },
                               release: { model.command(.actuator(axis: .footrest, direction: .stop)) })
                }
                HStack(spacing: 8) {
                    HoldButton(title: "Extend", systemImage: "arrow.right.to.line", disabled: locked,
                               press: { model.command(.actuator(axis: .legExtension, direction: .upOrExtend)) },
                               release: { model.command(.actuator(axis: .legExtension, direction: .stop)) })
                    HoldButton(title: "Retract", systemImage: "arrow.left.to.line", disabled: locked,
                               press: { model.command(.actuator(axis: .legExtension, direction: .downOrRetract)) },
                               release: { model.command(.actuator(axis: .legExtension, direction: .stop)) })
                }
                LevelPicker(title: "Zero Gravity", systemImage: "figure.seated.side.air.upper",
                            levels: [0, 1, 2], offLabel: "Upright", current: Int(s?.zeroGravity ?? 0), disabled: locked) {
                    model.command(.zeroGravity(position: UInt8($0)))
                }
            }

            Section("Heat") {
                LevelPicker(title: "Back", systemImage: "flame", levels: Array(0...3), current: Int(s?.heatBack ?? 0), disabled: locked) {
                    model.command(.heat(zone: .back, level: UInt8($0)))
                }
                LevelPicker(title: "Feet", systemImage: "flame", levels: Array(0...3), current: Int(s?.heatFoot ?? 0), disabled: locked) {
                    model.command(.heat(zone: .foot, level: UInt8($0)))
                }
            }

            Section("Comfort") {
                LevelPicker(title: "Volume", systemImage: "speaker.wave.2", levels: [0, 2, 4, 6, 8, 9], offLabel: "Mute", current: Int(s?.volume ?? 0), disabled: locked) {
                    model.command(.volume(level: UInt8($0)))
                }
                Toggle(isOn: binding(s?.ledOn) { model.command(.ledLights(on: $0)) }) { Label("Lights", systemImage: "lightbulb") }
                Toggle(isOn: binding(s?.sleepMode) { model.command(.sleepMode(on: $0)) }) { Label("Sleep Mode", systemImage: "moon") }
                Toggle(isOn: binding(s?.rockingChair) { model.command(.rockingChair(on: $0)) }) { Label("Rocking", systemImage: "arrow.left.arrow.right") }
                Toggle(isOn: binding(s?.voiceControl) { model.command(.voiceControl(on: $0)) }) { Label("Voice Control", systemImage: "mic") }
            }
            .disabled(locked)
        }
        .listStyle(.insetGrouped)
    }

    private func binding(_ value: Bool?, _ set: @escaping (Bool) -> Void) -> Binding<Bool> {
        Binding(get: { value ?? false }, set: set)
    }
}

/// What's running and how long is left.
struct NowPlaying: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let s = model.status
        let run = model.snapshot?.routineRun
        VStack(alignment: .leading, spacing: 8) {
            HStack(alignment: .firstTextBaseline) {
                VStack(alignment: .leading, spacing: 2) {
                    Text(title).font(.title3.weight(.semibold))
                    Text(subtitle).font(.subheadline).foregroundStyle(.secondary)
                }
                Spacer()
                if let s, s.poweredOn, s.remainSeconds > 0 {
                    Text(formatMmss(secs: UInt32(s.remainSeconds)))
                        .font(.title2.monospacedDigit().weight(.medium))
                        .contentTransition(.numericText(countsDown: true))
                }
            }
            if let s, s.poweredOn, s.remainSeconds + s.elapsedSeconds > 0 {
                ProgressView(value: Double(s.elapsedSeconds), total: Double(s.remainSeconds + s.elapsedSeconds))
            }
            if let run, run.active {
                HStack {
                    Text("Step \(run.stepIndex + 1) of \(run.totalSteps): \(run.stepTitle)")
                        .font(.footnote)
                    Spacer()
                    Text(formatMmss(secs: run.stepRemainingSecs)).font(.footnote.monospacedDigit())
                }
                .foregroundStyle(.secondary)
            }
        }
        .padding(.vertical, 4)
    }

    private var title: String {
        guard let snap = model.snapshot else { return "Waiting for the chair" }
        if !model.chairConnected { return "Chair not connected" }
        if snap.routineRun.active { return snap.routineRun.routineName ?? "Routine" }
        let s = snap.status
        if !s.poweredOn { return "Off" }
        if s.autoProgramId > 0 { return autoProgramName(id: s.autoProgramId) }
        return "Manual massage"
    }

    private var subtitle: String {
        guard let snap = model.snapshot, model.chairConnected else { return model.snapshot?.connectedDeviceName ?? "" }
        let s = snap.status
        if snap.routineRun.active { return snap.routineRun.paused ? "Routine paused" : "Custom routine" }
        if !s.poweredOn { return "Ready" }
        if s.paused { return "Paused" }
        if s.shoulderAdjustCountdown > 0 { return "Finding your shoulders…" }
        return s.autoProgramId > 0 ? "Built-in program" : "Running"
    }
}

/// Backrest and legrest positions.
struct ReclineGauges: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let m = model.status?.mechs
        HStack(spacing: 16) {
            gauge("Backrest", Double(m?.backrest ?? 0))
            gauge("Legrest", Double(m?.legrest ?? 0))
        }
        .padding(.vertical, 2)
    }

    private func gauge(_ name: String, _ raw: Double) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack {
                Text(name).font(.caption)
                Spacer()
                Text("\(Int(raw / 2))%").font(.caption.monospacedDigit())
            }
            .foregroundStyle(.secondary)
            ProgressView(value: raw, total: 200)
        }
    }
}
