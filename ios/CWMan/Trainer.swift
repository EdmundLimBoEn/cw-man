import SwiftUI

struct Trainer: View {
    let radio: Radio
    private var practice: Practice { radio.practice }

    var body: some View {
        Picker("Practice", selection: Binding(get: { practice.direction }, set: { radio.start(practice.level, $0) })) {
            ForEach(Direction.allCases, id: \.self) { Text($0.rawValue).tag($0) }
        }.pickerStyle(.segmented).padding(.horizontal, 18)

        if practice.direction == .playground {
            Text("Playground").font(.largeTitle.bold())
            KeyDeck(radio: radio)
        } else if let drill = radio.drill, let level = radio.level {
            Menu {
                ForEach(practice.levels.indices, id: \.self) { index in
                    Button("\(index + 1). \(practice.levels[index].title)") {
                        radio.start(index, practice.direction)
                    }
                }
            } label: {
                VStack(spacing: 5) {
                    HStack {
                        Text("Level \(practice.level + 1)").font(.largeTitle.bold()).foregroundStyle(.white)
                        Image(systemName: "chevron.down").font(.footnote)
                    }
                    Text(level.title).foregroundStyle(Night.dim)
                }
            }.accessibilityHint("Choose a level")

            if !radio.feedback.isEmpty {
                Text(radio.feedback).foregroundStyle(Night.accent).font(.system(.body, design: .monospaced))
                    .padding(.horizontal)
            }
            if drill.finished {
                Text(drill.complete ? "Level complete" : "Three mistakes").font(.title2)
                if drill.complete && practice.level + 1 < practice.levels.count {
                    Button("Next level") { radio.start(practice.level + 1, practice.direction) }.buttonStyle(Primary())
                }
                Button("Try again") { radio.start(practice.level, practice.direction) }
            } else if practice.direction == .send {
                KeyDeck(radio: radio, target: drill.target)
                if !level.challenge {
                    Button("Listen to target") { radio.audio.toggle(restart: true) }
                        .disabled(radio.audio.duration == 0)
                }
            } else {
                Player(radio: radio)
                HStack {
                    Text("What did you hear?")
                    if !level.challenge {
                        Button("Hint · \(radio.hints)/3") { radio.hints += 1 }
                            .disabled(radio.hints >= 3).frame(minHeight: 44)
                    }
                }
                if radio.hints > 0 {
                    Text(radio.hints == 3 ? "\(drill.target)   \(drill.pattern)" : drill.pattern)
                        .font(.system(.title3, design: .monospaced)).foregroundStyle(Night.accent)
                    if radio.hints == 2 { HintGrid(items: drill.items) }
                }
                if !radio.singleKey { CopyBox(radio: radio) }
                Deck(radio: radio)
            }
            Text("\(drill.hits) of \(drill.attempts) correct overall  ·  \(drill.mistakes) mistakes this level")
                .font(.caption).foregroundStyle(Night.dim)
        }
    }
}

private struct HintGrid: View {
    let items: [String]
    @State private var patterns = [String: String]()
    var body: some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 105))], spacing: 8) {
            ForEach(items, id: \.self) { item in
                Text(item + "  " + (patterns[item] ?? ""))
            }
        }
        .font(.system(.footnote, design: .monospaced)).foregroundStyle(Night.dim)
        .padding(.horizontal)
        .task(id: items) {
            for item in items {
                patterns[item] = try? Core.ask(["op": "encode", "text": item]) as String
            }
        }
    }
}
