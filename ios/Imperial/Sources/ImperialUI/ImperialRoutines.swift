import AcornKit
import ImperialClient
import SwiftUI

/// Routines: run, pause, skip, stop; build and edit your own.
struct ImperialRoutines: View {
    @Environment(ImperialModel.self) private var model
    @State private var editing: Routine?

    var body: some View {
        let routines = model.snapshot?.routines ?? []
        let run = model.snapshot?.routineRun
        let locked = model.readOnly || !model.chairConnected
        List {
            ReadOnlyBanner()
            if let run, run.active {
                Section("Running") {
                    VStack(alignment: .leading, spacing: 6) {
                        Text(run.routineName ?? "Routine").font(.headline)
                        Text("Step \(run.stepIndex + 1) of \(run.totalSteps): \(run.stepTitle)").font(.subheadline)
                        HStack {
                            Text("This step \(formatMmss(secs: run.stepRemainingSecs))")
                            Spacer()
                            Text("Left \(formatMmss(secs: run.totalRemainingSecs))")
                        }
                        .font(.caption.monospacedDigit())
                        .foregroundStyle(.secondary)
                        ProgressView(value: Double(run.stepIndex), total: Double(max(run.totalSteps, 1)))
                    }
                    HStack(spacing: 10) {
                        Button {
                            model.send(run.paused ? .resumeRoutine : .pauseRoutine)
                        } label: {
                            Label(run.paused ? "Resume" : "Pause", systemImage: run.paused ? "play.fill" : "pause.fill").frame(maxWidth: .infinity)
                        }
                        Button { model.send(.nextRoutineStep) } label: {
                            Label("Next Step", systemImage: "forward.end.fill").frame(maxWidth: .infinity)
                        }
                        Button(role: .destructive) { model.send(.stopRoutine) } label: {
                            Label("Stop", systemImage: "stop.fill").frame(maxWidth: .infinity)
                        }
                    }
                    .buttonStyle(.bordered)
                    .labelStyle(.iconOnly)
                }
            }
            Section {
                ForEach(routines.filter { !routineIsBuiltin(id: $0.id) }, id: \.id) { r in
                    RoutineRow(routine: r, locked: locked, edit: { editing = r })
                        .swipeActions {
                            Button(role: .destructive) { model.send(.deleteRoutine(routineId: r.id)) } label: { Label("Delete", systemImage: "trash") }
                            Button { editing = cloneRoutine(source: r, existing: routines) } label: { Label("Duplicate", systemImage: "plus.square.on.square") }
                        }
                }
                Button {
                    editing = newRoutineTemplate(existing: routines)
                } label: {
                    Label("New Routine", systemImage: "plus")
                }
            } header: {
                Text("Your Routines")
            } footer: {
                Text("Tap to start. Swipe to duplicate or delete; tap the pencil to edit.")
            }
            Section("Built-in") {
                ForEach(routines.filter { routineIsBuiltin(id: $0.id) }, id: \.id) { r in
                    RoutineRow(routine: r, locked: locked, edit: { editing = cloneRoutine(source: r, existing: routines) })
                }
            }
        }
        .listStyle(.insetGrouped)
        .sheet(item: Binding(get: { editing.map(EditingRoutine.init) }, set: { editing = $0?.routine })) { item in
            RoutineEditor(original: item.routine) { saved in
                model.send(.saveRoutine(routine: saved))
                editing = nil
            }
        }
    }
}

private struct EditingRoutine: Identifiable {
    let routine: Routine
    var id: String { routine.id }
}

struct RoutineRow: View {
    @Environment(ImperialModel.self) private var model
    let routine: Routine
    let locked: Bool
    let edit: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Button {
                model.send(.startRoutine(routineId: routine.id))
            } label: {
                VStack(alignment: .leading, spacing: 3) {
                    Text(routine.name).font(.body.weight(.semibold)).foregroundStyle(.primary)
                    if !routine.description.isEmpty {
                        Text(routine.description).font(.subheadline).foregroundStyle(.secondary).lineLimit(2)
                    }
                    Text("\(routine.steps.count) steps · \(formatMmss(secs: routineTotalSecs(routine: routine)))")
                        .font(.caption).foregroundStyle(.tertiary)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .disabled(locked)
            Button(action: edit) {
                Image(systemName: routineIsBuiltin(id: routine.id) ? "plus.square.on.square" : "pencil")
            }
            .buttonStyle(.borderless)
            .accessibilityLabel(routineIsBuiltin(id: routine.id) ? "Copy and edit" : "Edit")
        }
    }
}

/// Editing a routine's name, steps and each step's settings.
struct RoutineEditor: View {
    let original: Routine
    let save: (Routine) -> Void
    @State private var routine: Routine
    @State private var fitMinutes = 30
    @Environment(\.dismiss) private var dismiss

    init(original: Routine, save: @escaping (Routine) -> Void) {
        self.original = original
        self.save = save
        _routine = State(initialValue: original)
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Name", text: $routine.name)
                    TextField("Description", text: $routine.description, axis: .vertical)
                    Toggle("Power off at the end", isOn: $routine.powerOffAtEnd)
                }
                Section {
                    ForEach(routine.steps.indices, id: \.self) { i in
                        NavigationLink {
                            StepEditor(step: $routine.steps[i])
                        } label: {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(routine.steps[i].title)
                                Text(stepSummary(routine.steps[i])).font(.caption).foregroundStyle(.secondary)
                            }
                        }
                    }
                    .onDelete { routine.steps.remove(atOffsets: $0) }
                    .onMove { routine.steps.move(fromOffsets: $0, toOffset: $1) }
                    Button {
                        routine.steps.append(blankStep(n: UInt32(routine.steps.count + 1)))
                    } label: {
                        Label("Add Step", systemImage: "plus")
                    }
                } header: {
                    Text("Steps · \(formatMmss(secs: routineTotalSecs(routine: routine)))")
                }
                Section {
                    Stepper("Fit to \(fitMinutes) minutes", value: $fitMinutes, in: 5...120, step: 5)
                    Button("Fit All Steps") {
                        routine.steps = fitStepsToMinutes(steps: routine.steps, minutes: UInt32(fitMinutes))
                    }
                } footer: {
                    Text("Stretches or shrinks every step so the whole routine lasts this long.")
                }
            }
            .navigationTitle(routine.name.isEmpty ? "Routine" : routine.name)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save(routine) }.disabled(routine.name.isEmpty || routine.steps.isEmpty)
                }
                ToolbarItem(placement: .topBarLeading) { EditButton() }
            }
            .onAppear { fitMinutes = max(5, Int(routineTotalSecs(routine: routine)) / 60) }
        }
    }

    private func stepSummary(_ s: RoutineStep) -> String {
        let mode: String
        switch s.mode {
        case .auto(let id): mode = autoProgramName(id: id)
        case .manual(let upper, let lower, _, _, _, _):
            mode = techniqueLabel(t: upper) + (lower != nil ? " + " + lowerTechniqueLabel(t: lower) : "")
        }
        return "\(formatMmss(secs: s.durationSecs)) · \(mode)"
    }
}

/// One step's settings.
struct StepEditor: View {
    @Binding var step: RoutineStep
    private let programs = autoPrograms()

    var body: some View {
        Form {
            Section {
                TextField("Title", text: $step.title)
                Stepper("Length \(formatMmss(secs: step.durationSecs))", value: $step.durationSecs, in: 30...3600, step: 30)
            }
            Section("Massage") {
                Picker("Kind", selection: Binding(
                    get: { if case .auto = step.mode { return 1 } else { return 0 } },
                    set: { kind in
                        if kind == 1, case .manual = step.mode { step.mode = .auto(programId: programs.first?.id ?? 1) }
                        if kind == 0, case .auto = step.mode { step.mode = blankStep(n: 1).mode }
                    })) {
                    Text("Manual").tag(0)
                    Text("Built-in Program").tag(1)
                }
                .pickerStyle(.segmented)
                switch step.mode {
                case .auto(let id):
                    Picker("Program", selection: Binding(get: { id }, set: { step.mode = .auto(programId: $0) })) {
                        ForEach(programs, id: \.id) { Text($0.name).tag($0.id) }
                    }
                case .manual(let upper, let lower, let zone, let width, let speed, let strength):
                    let set = { (u: MassageTechnique, l: LowerMechTechnique?, z: FocusZone, w: MassageWidth, sp: UInt8, st: UInt8) in
                        step.mode = .manual(upperTechnique: u, lowerTechnique: l, focusZone: z, width: w, speed: sp, strength4d: st)
                    }
                    Picker("Upper", selection: Binding(get: { upper }, set: { set($0, lower, zone, width, speed, strength) })) {
                        ForEach(upperTechniques(), id: \.self) { Text(techniqueLabel(t: $0)).tag($0) }
                    }
                    Picker("Lower", selection: Binding(get: { lower }, set: { set(upper, $0, zone, width, speed, strength) })) {
                        Text("Off").tag(LowerMechTechnique?.none)
                        ForEach(lowerTechniques(), id: \.self) { Text(lowerTechniqueLabel(t: $0)).tag(Optional($0)) }
                    }
                    Picker("Focus", selection: Binding(get: { zone }, set: { set(upper, lower, $0, width, speed, strength) })) {
                        ForEach([FocusZone.whole, .partial, .point], id: \.self) { Text(focusZoneLabel(z: $0)).tag($0) }
                    }
                    Picker("Width", selection: Binding(get: { width }, set: { set(upper, lower, zone, $0, speed, strength) })) {
                        ForEach([MassageWidth.narrow, .medium, .wide], id: \.self) { Text(widthLabel(w: $0)).tag($0) }
                    }
                    Stepper("Speed \(speed)", value: Binding(get: { speed }, set: { set(upper, lower, zone, width, $0, strength) }), in: 1...5)
                    Stepper("4D depth \(strength)", value: Binding(get: { strength }, set: { set(upper, lower, zone, width, speed, $0) }), in: 0...5)
                }
            }
            Section("Comfort") {
                Stepper("Zero gravity \(step.zeroGravity)", value: $step.zeroGravity, in: 0...2)
                Stepper("Back heat \(step.heatBack)", value: $step.heatBack, in: 0...3)
                Stepper("Foot heat \(step.heatFoot)", value: $step.heatFoot, in: 0...3)
                Stepper("Airbags \(step.airAll)", value: $step.airAll, in: 0...5)
                Stepper("Foot rollers \(step.footRollers)", value: $step.footRollers, in: 0...3)
                Stepper("Calf rollers \(step.calfRollers)", value: $step.calfRollers, in: 0...3)
            }
        }
        .navigationTitle(step.title)
        .navigationBarTitleDisplayMode(.inline)
    }
}
