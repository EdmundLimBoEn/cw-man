import SwiftUI
import AVFoundation

enum Night {
    static let background = Color(red: 0.063, green: 0.067, blue: 0.086)
    static let accent = Color(red: 0.73, green: 0.76, blue: 0.93)
    static let dim = Color(red: 0.71, green: 0.72, blue: 0.78)
    static let line = Color(red: 0.27, green: 0.29, blue: 0.34)
    static let pad = Color(red: 0.13, green: 0.14, blue: 0.18)
}

@main
struct CWManApp: App {
    var body: some Scene {
        WindowGroup { Console().preferredColorScheme(.dark).tint(Night.accent) }
    }
}

struct Console: View {
    @State private var radio = Radio()
    @Environment(\.scenePhase) private var phase

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 10) {
                Image(systemName: "waveform").foregroundStyle(Night.accent)
                Text("CW MAN").tracking(1).bold()
                Spacer()
                Text(radio.settings.call).foregroundStyle(Night.dim)
                Button {
                    radio.keyer.clear()
                    radio.audio.suspend()
                    radio.editing = true
                } label: {
                    Image(systemName: "slider.horizontal.3").frame(width: 44, height: 44)
                }.accessibilityLabel("Settings")
            }.font(.subheadline).padding(.horizontal, 16)

            GeometryReader { bounds in
                ScrollView {
                    VStack(spacing: 14) {
                        if radio.page == .trainer { Trainer(radio: radio) }
                        else { QSO(radio: radio) }
                        if let issue = radio.problem ?? radio.audio.problem ?? radio.keyer.problem {
                            Text(issue).foregroundStyle(Night.accent)
                            Button("Try again") {
                                radio.problem = nil
                                radio.audio.problem = nil
                                radio.configure(radio.settings)
                            }
                        }
                    }
                    .padding(.vertical, 12)
                    .frame(maxWidth: 600, minHeight: bounds.size.height)
                    .frame(maxWidth: .infinity)
                    .multilineTextAlignment(.center)
                }.scrollDisabled(!radio.keyer.held.isEmpty)
            }
            Divider()
            HStack {
                ForEach(Page.allCases, id: \.self) { page in
                    Button {
                        radio.switchPage(page)
                    } label: {
                        VStack(spacing: 4) {
                            Image(systemName: page == .trainer ? "headphones" : "antenna.radiowaves.left.and.right")
                            Text(page.rawValue).font(.caption)
                        }.frame(maxWidth: .infinity, minHeight: 52)
                    }
                    .foregroundStyle(radio.page == page ? Night.accent : Night.dim)
                    .accessibilityAddTraits(radio.page == page ? .isSelected : [])
                }
            }
        }
        .background(Night.background.ignoresSafeArea())
        .background {
            if !radio.editing && radio.active {
                HardwareKeyboard(handle: radio.press).frame(width: 0, height: 0)
            }
        }
        .task { radio.configure(radio.settings) }
        .sheet(isPresented: $radio.editing, onDismiss: { radio.refresh() }) {
            SettingsSheet(radio: radio, draft: radio.settings)
        }
        .onChange(of: phase) { _, value in
            radio.active = value == .active
            if radio.active { radio.refresh() }
            else { radio.keyer.clear(); radio.audio.suspend() }
        }
        .onReceive(NotificationCenter.default.publisher(for: AVAudioSession.interruptionNotification)) { note in
            if let type = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
               type == AVAudioSession.InterruptionType.began.rawValue {
                radio.keyer.clear()
                radio.audio.suspend()
            } else if radio.active { radio.refresh() }
        }
    }
}

struct SettingsSheet: View {
    let radio: Radio
    @State var draft: Settings
    @State private var problem = ""
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section("Station") {
                    TextField("Call sign", text: $draft.call)
                    TextField("Name", text: $draft.name)
                    if !problem.isEmpty { Text(problem).foregroundStyle(Night.accent) }
                }.textInputAutocapitalization(.characters).autocorrectionDisabled()
                Section("Practice") {
                    Toggle("Koch order", isOn: $draft.koch)
                    Toggle("Shuffle keys", isOn: $draft.shuffle)
                    Stepper("Character speed · \(draft.wpm) WPM", value: $draft.wpm, in: 5...45)
                        .onChange(of: draft.wpm) { _, speed in draft.effective = min(speed, draft.effective) }
                    Stepper("Farnsworth · \(draft.effective) WPM", value: $draft.effective, in: 5...draft.wpm)
                    Stepper("Extra spacing · \(draft.spacing) dits", value: $draft.spacing, in: 0...20)
                    Stepper("Pitch · \(draft.pitch) Hz", value: $draft.pitch, in: 400...1000, step: 25)
                }
                Section("Keying") {
                    Picker("Key", selection: $draft.mode) {
                        ForEach(KeyMode.allCases, id: \.self) { Text($0.title).tag($0) }
                    }
                    Stepper("Tolerance · \(Int((draft.tolerance * 100).rounded()))%",
                            value: $draft.tolerance, in: 0.2...1.2, step: 0.1)
                    Text("Use space for a straight key. For paddles, use left and right arrows, Control keys, 1 and 3, or 9 and 0.")
                    Button("Connect MIDI") { radio.midi.connect() }
                    Text(radio.midi.status)
                    Text("MIDI notes 0 or 60 key straight. Use 1 and 2 or 61 and 62 as paddles.")
                }
                Section("On air") {
                    Picker("Preset", selection: $draft.preset) {
                        ForEach(radio.practice.presets, id: \.self) { Text($0.title).tag($0) }
                    }
                    Toggle("Band effects", isOn: $draft.air)
                    if draft.air {
                        Stepper("Difficulty · \(draft.difficulty)", value: $draft.difficulty, in: 1...3)
                        Picker("Filter", selection: $draft.filter) {
                            Text("250 Hz").tag(250)
                            Text("500 Hz").tag(500)
                        }
                        if draft.preset != .sg20 {
                            Picker("Band", selection: $draft.band) {
                                ForEach([80, 40, 20, 15, 10], id: \.self) { Text("\($0) m").tag($0) }
                            }
                        }
                    }
                }
            }
            .navigationTitle("Settings")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button("Done", action: save) }
            }
        }
    }

    private func save() {
        draft.call = draft.call.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        draft.name = draft.name.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        guard (try? Core.ask(["op": "valid", "call": draft.call]) as Bool) == true else {
            problem = "Enter a valid call sign."
            return
        }
        guard !draft.name.isEmpty, draft.name.count <= 24,
              draft.name.allSatisfy({ $0.isASCII && ($0.isLetter || $0.isNumber || " -".contains($0)) }) else {
            problem = "Use up to 24 letters, digits, spaces or hyphens."
            return
        }
        radio.configure(draft)
        dismiss()
    }
}

struct Primary: ButtonStyle {
    @Environment(\.isEnabled) private var enabled
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.font(.headline)
            .frame(maxWidth: .infinity, minHeight: 48)
            .foregroundStyle(enabled ? Night.background : Night.dim)
            .background(enabled ? Night.accent : Night.pad, in: Capsule())
            .opacity(configuration.isPressed ? 0.7 : 1)
            .padding(.horizontal, 18)
    }
}
