import AcornKit
import ImperialClient
import SwiftUI

/// Manual massage: techniques per mech, focus, width, speed, 4D, airbags, rollers, heat.
struct ImperialManual: View {
    @Environment(ImperialModel.self) private var model
    @State private var mech: MechSelector = .upper

    var body: some View {
        let s = model.status
        let locked = model.readOnly || !model.chairConnected
        List {
            ReadOnlyBanner()
            Section {
                Picker("Mechanism", selection: $mech) {
                    Text("Upper").tag(MechSelector.upper)
                    Text("Lower").tag(MechSelector.lower)
                    Text("Both").tag(MechSelector.both)
                }
                .pickerStyle(.segmented)
                .listRowSeparator(.hidden)
                MechStatus()
            } footer: {
                Text("Upper works the neck, shoulders and back; lower the lower back and seat. Both moves them together.")
            }

            if mech != .lower {
                Section("Upper Technique") {
                    ChoiceGrid(options: upperTechniques().map { ($0, techniqueLabel(t: $0)) },
                               current: s.flatMap { upperTechniqueFromCode(code: $0.upperManualMode) },
                               disabled: locked) { model.command(.upperTechnique(technique: $0)) }
                }
            }
            if mech != .upper {
                Section("Lower Technique") {
                    ChoiceGrid(options: lowerTechniques().map { ($0, lowerTechniqueLabel(t: $0)) },
                               current: s.flatMap { lowerTechniqueFromCode(code: $0.lowerManualMode) },
                               columns: 4, disabled: locked) { model.command(.lowerTechnique(technique: $0)) }
                }
            }

            Section("Position") {
                let zoneCode = mech == .lower ? s?.lowerFocusZone : s?.upperFocusZone
                ChoiceGrid(options: [(FocusZone.whole, focusZoneLabel(z: .whole)), (.partial, focusZoneLabel(z: .partial)), (.point, focusZoneLabel(z: .point))],
                           current: zoneCode.flatMap { focusZoneFromCode(code: $0) },
                           disabled: locked) { model.command(.focusZone(mech: mech, zone: $0)) }
                HStack(spacing: 8) {
                    HoldButton(title: "Move Up", systemImage: "arrow.up", disabled: locked,
                               press: { model.command(.actuator(axis: .mechPosition, direction: .upOrExtend)) },
                               release: { model.command(.actuator(axis: .mechPosition, direction: .stop)) })
                    HoldButton(title: "Move Down", systemImage: "arrow.down", disabled: locked,
                               press: { model.command(.actuator(axis: .mechPosition, direction: .downOrRetract)) },
                               release: { model.command(.actuator(axis: .mechPosition, direction: .stop)) })
                }
                if (s?.shoulderAdjustCountdown ?? 0) > 0 {
                    Button("Skip Shoulder Adjustment") { model.command(.skipShoulderAdjust) }
                        .disabled(locked)
                }
            }

            Section("Intensity") {
                VStack(alignment: .leading, spacing: 8) {
                    Text("Roller Width").font(.subheadline.weight(.medium))
                    ChoiceGrid(options: [(MassageWidth.narrow, widthLabel(w: .narrow)), (.medium, widthLabel(w: .medium)), (.wide, widthLabel(w: .wide))],
                               current: s.flatMap { widthFromCode(code: $0.widthLevel) },
                               disabled: locked) { model.command(.width(width: $0)) }
                }
                .padding(.vertical, 4)
                LevelPicker(title: "Speed", systemImage: "speedometer", levels: Array(1...5), offLabel: nil,
                            current: Int((mech == .lower ? s?.lowerSpeed : s?.upperSpeed) ?? 0), disabled: locked) {
                    model.command(.speed(mech: mech, level: UInt8($0)))
                }
                LevelPicker(title: "4D Depth", systemImage: "cube", levels: Array(0...5), current: Int(s?.strength4d ?? 0), disabled: locked) {
                    model.command(.strength4D(level: UInt8($0)))
                }
            }

            Section {
                AirbagRow(title: "All", zone: .all, level: s?.airAllLevel, live: s.map { airbagsInflating(air: $0.airLive) } ?? false, locked: locked)
                AirbagRow(title: "Shoulders", zone: .shoulder, level: s?.airShoulderLevel, live: s?.airLive.shoulder ?? false, locked: locked)
                AirbagRow(title: "Arms", zone: .arm, level: s?.airArmLevel, live: s?.airLive.shoulder ?? false, locked: locked)
                AirbagRow(title: "Back", zone: .back, level: s?.airBackLevel, live: s?.airLive.back ?? false, locked: locked)
                AirbagRow(title: "Hips / Seat", zone: .hips, level: s?.airHipLevel, live: s?.airLive.hips ?? false, locked: locked)
                AirbagRow(title: "Calves / Legs", zone: .calfLeg, level: s?.airLegLevel, live: s?.airLive.calfLeg ?? false, locked: locked)
                AirbagRow(title: "Feet", zone: .foot, level: s?.airFootLevel, live: s?.airLive.foot ?? false, locked: locked)
                Button("All Airbags Off", role: .destructive) { model.command(.airbagToggle(zone: .all, on: false)) }
                    .disabled(locked)
            } header: {
                Text("Airbags")
            } footer: {
                Text("A dot means that zone is inflating right now.")
            }

            Section("Rollers & Heat") {
                LevelPicker(title: "Foot Rollers", systemImage: "shoeprints.fill", levels: Array(0...3), current: Int(s?.footRollerSpeed ?? 0), disabled: locked) {
                    model.command(.footRollers(speed: UInt8($0)))
                }
                LevelPicker(title: "Calf Rollers", systemImage: "figure.walk", levels: Array(0...3), current: Int(s?.calfRollerSpeed ?? 0), disabled: locked) {
                    model.command(.calfRollers(speed: UInt8($0)))
                }
                LevelPicker(title: "Back Heat", systemImage: "flame", levels: Array(0...3), current: Int(s?.heatBack ?? 0), disabled: locked) {
                    model.command(.heat(zone: .back, level: UInt8($0)))
                }
                LevelPicker(title: "Foot Heat", systemImage: "flame", levels: Array(0...3), current: Int(s?.heatFoot ?? 0), disabled: locked) {
                    model.command(.heat(zone: .foot, level: UInt8($0)))
                }
            }
        }
        .listStyle(.insetGrouped)
    }
}

struct AirbagRow: View {
    @Environment(ImperialModel.self) private var model
    let title: String
    let zone: AirbagZone
    let level: UInt8?
    let live: Bool
    let locked: Bool

    var body: some View {
        LevelPicker(title: title + (live ? "  ●" : ""), levels: Array(0...5), current: Int(level ?? 0), disabled: locked) {
            model.command(.airbagStrength(zone: zone, level: UInt8($0)))
        }
    }
}

/// Where each mech is and whether it's working, from the live frame.
struct MechStatus: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        let m = model.status?.mechs
        HStack(spacing: 16) {
            mech("Upper", pct: m.map { Double($0.upperTrack) - 65 } ?? 0, range: 185, kneading: m?.upperKneading ?? false, moving: m?.upperTravelling ?? false)
            mech("Lower", pct: Double(m?.lowerTrack ?? 0), range: 119, kneading: m?.lowerKneading ?? false, moving: m?.lowerTravelling ?? false)
        }
        .padding(.vertical, 2)
    }

    private func mech(_ name: String, pct: Double, range: Double, kneading: Bool, moving: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            HStack(spacing: 6) {
                Text(name).font(.caption.weight(.medium))
                if kneading { Image(systemName: "arrow.triangle.2.circlepath").font(.caption2).accessibilityLabel("kneading") }
                if moving { Image(systemName: "arrow.up.arrow.down").font(.caption2).accessibilityLabel("moving") }
            }
            .foregroundStyle(.secondary)
            ProgressView(value: max(0, min(pct, range)), total: range)
        }
    }
}
