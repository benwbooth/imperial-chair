import AcornKit
import ImperialClient
import SwiftUI

/// The chair's built-in programs, session length and 4D strength, and
/// recording programs into editable routines (captures).
struct ImperialPrograms: View {
    @Environment(ImperialModel.self) private var model
    private let programs = autoPrograms()

    var body: some View {
        let s = model.status
        let locked = model.readOnly || !model.chairConnected
        List {
            ReadOnlyBanner()
            Section("Session") {
                LevelPicker(title: "Length (minutes)", systemImage: "timer", levels: [10, 20, 30], offLabel: nil,
                            current: Int(s.map { sessionMinutes(status: $0) } ?? 0), disabled: locked) {
                    model.command(.sessionTimer(minutes: UInt8($0)))
                }
                LevelPicker(title: "4D Strength", systemImage: "cube", levels: Array(0...5), current: Int(s?.strength4d ?? 0), disabled: locked) {
                    model.command(.strength4D(level: UInt8($0)))
                }
            }
            ForEach(categories, id: \.self) { category in
                Section(category) {
                    ForEach(programs.filter { $0.category == category }, id: \.id) { p in
                        ProgramRow(program: p, running: s?.poweredOn == true && s?.autoProgramId == p.id, locked: locked)
                    }
                }
            }
            CapturesSection()
        }
        .listStyle(.insetGrouped)
    }

    private var categories: [String] {
        var seen: [String] = []
        for p in programs where !seen.contains(p.category) { seen.append(p.category) }
        return seen
    }
}

struct ProgramRow: View {
    @Environment(ImperialModel.self) private var model
    let program: AutoProgram
    let running: Bool
    let locked: Bool
    @State private var details = false

    var body: some View {
        Button {
            model.command(.autoProgram(programId: program.id))
        } label: {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 3) {
                    HStack(spacing: 6) {
                        Text(program.name).font(.body.weight(.semibold)).foregroundStyle(.primary)
                        if running { Image(systemName: "waveform").foregroundStyle(Color.accentColor).symbolEffect(.variableColor.iterative) }
                    }
                    Text(program.subtitle).font(.subheadline).foregroundStyle(.secondary).lineLimit(2)
                    Text("\(program.intensity) · \(program.defaultMins) min").font(.caption).foregroundStyle(.tertiary)
                }
                Spacer()
                Image(systemName: running ? "checkmark.circle.fill" : "play.circle")
                    .font(.title2)
                    .foregroundStyle(running ? Color.accentColor : Color.secondary)
            }
        }
        .disabled(locked)
        .contextMenu {
            Text(program.targetZones)
            Text(program.techniques)
        }
        .accessibilityHint("Starts this program on the chair")
    }
}

/// Recording what the chair does into editable routines.
struct CapturesSection: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let cap = model.snapshot?.captureRun
        let captures = model.snapshot?.captures ?? []
        Section {
            if let cap, cap.active {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Recording \(cap.currentProgramName ?? "the chair")…").font(.subheadline.weight(.semibold))
                    if cap.coolingDown {
                        Text("Letting the motors cool: \(formatMmss(secs: cap.cooldownRemainingSecs))").font(.caption).foregroundStyle(.secondary)
                    } else {
                        Text("\(formatMmss(secs: cap.elapsedSecs)) · \(cap.framesRecorded) frames · \(cap.phasesDetected) stages")
                            .font(.caption.monospacedDigit()).foregroundStyle(.secondary)
                    }
                    if cap.queueTotal > 1 {
                        ProgressView(value: Double(cap.queueIndex), total: Double(cap.queueTotal))
                    }
                }
                Button("Stop & Save Recording", role: .destructive) { model.send(.stopCapture) }
            } else {
                Button {
                    model.send(.startPassiveCapture)
                } label: {
                    Label("Record What's Running", systemImage: "record.circle")
                }
                .disabled(!model.chairConnected)
            }
            Toggle(isOn: Binding(get: { cap?.autoPassive ?? false }, set: { model.send(.setAutoCapture(enabled: $0)) })) {
                Label("Record Every Built-in Program", systemImage: "wand.and.stars")
            }
            .disabled(!model.chairConnected)
            ForEach(captures, id: \.id) { c in
                VStack(alignment: .leading, spacing: 2) {
                    Text(c.programName).font(.subheadline.weight(.medium))
                    Text("\(formatMmss(secs: c.durationSecs)) · \(c.stageCount) stages" + (c.generatedRoutineId != nil ? " · routine made" : ""))
                        .font(.caption).foregroundStyle(.secondary)
                }
                .swipeActions {
                    Button(role: .destructive) { model.send(.deleteCapture(captureId: c.id)) } label: { Label("Delete", systemImage: "trash") }
                    Button { model.send(.transformCapture(captureId: c.id)) } label: { Label("Make Routine", systemImage: "list.bullet.rectangle") }
                        .tint(.accentColor)
                }
            }
        } header: {
            Text("Recordings")
        } footer: {
            Text("A recording turns a built-in program into a routine you can edit. Swipe a recording to make a routine from it again or delete it.")
        }
    }
}
