import AcornKit
import ImperialClient
import SwiftUI

/// A row of level buttons (Off, 1…n) with the current one highlighted.
struct LevelPicker: View {
    let title: String
    var systemImage: String? = nil
    let levels: [Int]
    var offLabel: String? = "Off"
    let current: Int
    var disabled = false
    let pick: (Int) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let systemImage {
                Label(title, systemImage: systemImage).font(.subheadline.weight(.medium))
            } else {
                Text(title).font(.subheadline.weight(.medium))
            }
            HStack(spacing: 6) {
                ForEach(levels, id: \.self) { level in
                    let on = level == current
                    Button {
                        pick(level)
                    } label: {
                        Text(level == 0 && offLabel != nil ? offLabel! : "\(level)")
                            .font(.subheadline.weight(on ? .semibold : .regular))
                            .frame(maxWidth: .infinity, minHeight: 34)
                    }
                    .buttonStyle(.plain)
                    .background(on ? Color.accentColor : Color(.tertiarySystemFill), in: .rect(cornerRadius: 9))
                    .foregroundStyle(on ? Color.white : Color.primary)
                    .accessibilityLabel("\(title) \(level == 0 ? "off" : "level \(level)")")
                    .accessibilityAddTraits(on ? .isSelected : [])
                }
            }
            .disabled(disabled)
            .opacity(disabled ? 0.45 : 1)
        }
        .padding(.vertical, 4)
    }
}

/// A choice among named options, current one highlighted (wraps to rows).
struct ChoiceGrid<T: Hashable>: View {
    let options: [(T, String)]
    let current: T?
    var columns = 3
    var disabled = false
    let pick: (T) -> Void

    var body: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: columns), spacing: 6) {
            ForEach(options, id: \.0) { value, label in
                let on = value == current
                Button { pick(value) } label: {
                    Text(label)
                        .font(.subheadline.weight(on ? .semibold : .regular))
                        .multilineTextAlignment(.center)
                        .lineLimit(2)
                        .minimumScaleFactor(0.8)
                        .frame(maxWidth: .infinity, minHeight: 40)
                        .padding(.horizontal, 4)
                }
                .buttonStyle(.plain)
                .background(on ? Color.accentColor : Color(.tertiarySystemFill), in: .rect(cornerRadius: 10))
                .foregroundStyle(on ? Color.white : Color.primary)
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
        .disabled(disabled)
        .opacity(disabled ? 0.45 : 1)
    }
}

/// Runs while held: `press` on touch down, `release` on lift (recline,
/// mech position), like the chair's remote.
struct HoldButton: View {
    let title: String
    let systemImage: String
    var disabled = false
    let press: () -> Void
    let release: () -> Void
    @State private var held = false

    var body: some View {
        Label(title, systemImage: systemImage)
            .font(.subheadline.weight(.medium))
            .frame(maxWidth: .infinity, minHeight: 48)
            .background(held ? Color.accentColor.opacity(0.85) : Color(.tertiarySystemFill), in: .rect(cornerRadius: 12))
            .foregroundStyle(held ? Color.white : Color.primary)
            .opacity(disabled ? 0.45 : 1)
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { _ in
                        if !held && !disabled {
                            held = true
                            UIImpactFeedbackGenerator(style: .light).impactOccurred()
                            press()
                        }
                    }
                    .onEnded { _ in
                        if held {
                            held = false
                            release()
                        }
                    }
            )
            .accessibilityAddTraits(.isButton)
            .accessibilityHint("Hold to move; let go to stop")
    }
}

/// "Read-only: commands are off" with the Unlock button, above any control screen.
struct ReadOnlyBanner: View {
    @Environment(ImperialModel.self) private var model

    var body: some View {
        if model.chairConnected && model.readOnly {
            HStack(spacing: 12) {
                Image(systemName: "lock.fill").foregroundStyle(.orange)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Read-only").font(.subheadline.weight(.semibold))
                    Text("The server only watches the chair until you unlock control.")
                        .font(.caption).foregroundStyle(.secondary)
                }
                Spacer()
                Button("Unlock") { model.send(.setReadOnly(readOnly: false)) }
                    .buttonStyle(.borderedProminent)
                    .tint(.orange)
            }
        }
    }
}
