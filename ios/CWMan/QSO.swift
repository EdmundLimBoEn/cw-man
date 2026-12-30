import SwiftUI

struct QSO: View {
    let radio: Radio

    var body: some View {
        if let c = radio.contact {
            HStack {
                Text(radio.settings.preset.title + (radio.settings.air ? " · On air" : " · Clean"))
                Spacer()
                Menu {
                    Button("Repeat · AGN") { radio.qso("repeat") }
                    Button("Slower · QRS") { radio.qso("slower") }
                    Button("Send twice · QSZ") { radio.qso("double") }
                    Button("Call sign · CALL?") { radio.qso("call") }
                    Divider()
                    Button("Change preset") {
                        radio.practice.endContact()
                        radio.refresh()
                    }
                    Button("New contact") { radio.qso("start") }
                } label: {
                    Label("Operator", systemImage: "ellipsis.circle")
                }
            }.font(.subheadline).foregroundStyle(Night.dim).padding(.horizontal, 20)
            switch c.phase {
            case .receive:
                Text("Receiving").font(.largeTitle.bold())
                Player(radio: radio)
                CopyBox(radio: radio)
                Deck(radio: radio)
            case .checked:
                Text("Copy checked").font(.largeTitle.bold())
                Text("\(Int(c.accuracy.rounded()))%  ·  \(c.feedback)").foregroundStyle(Night.accent)
                Comparison(yours: c.yours, sent: c.sent)
                Player(radio: radio)
                Button("Send your reply") { radio.qso("send") }.buttonStyle(Primary())
            case .send:
                Text("Send your reply").font(.largeTitle.bold())
                Text("\(radio.settings.call) to \(c.partner)").foregroundStyle(Night.dim)
                if !c.feedback.isEmpty { Text(c.feedback).foregroundStyle(Night.accent) }
                KeyDeck(radio: radio, target: c.tx)
            case .done:
                Text("Contact complete").font(.largeTitle.bold())
                Text(c.partner).foregroundStyle(Night.dim)
                Player(radio: radio)
                Button("New contact") { radio.qso("start") }.buttonStyle(Primary())
            }
        } else {
            Text("Practice a QSO").font(.largeTitle.bold())
            Text("Copy the other station, check your work, then key your reply.")
                .foregroundStyle(Night.dim).padding(.horizontal, 28)
            Picker("Preset", selection: Binding(get: { radio.settings.preset }, set: { preset in
                var settings = radio.settings
                settings.preset = preset
                radio.configure(settings)
            })) {
                ForEach(radio.practice.presets, id: \.self) { Text($0.title).tag($0) }
            }.pickerStyle(.wheel).frame(height: 168).clipped()
            Picker("Conditions", selection: Binding(get: { radio.settings.air }, set: { air in
                var settings = radio.settings
                settings.air = air
                radio.configure(settings)
            })) {
                Text("Clean").tag(false)
                Text("On air").tag(true)
            }.pickerStyle(.segmented).padding(.horizontal, 18)
            if !radio.practice.canAnswer {
                Text("Finish Callsigns to unlock Answer a CQ.").font(.footnote).foregroundStyle(Night.dim)
            }
            Button("Start contact") { radio.qso("start") }.buttonStyle(Primary())
        }
    }
}

private struct Comparison: View {
    let yours: String
    let sent: String

    var body: some View {
        let pairs = Array(zip(yours, sent))
        ViewThatFits(in: .horizontal) {
            rows(pairs, width: 26)
            rows(pairs, width: 20)
            rows(pairs, width: 14)
            rows(pairs, width: 9)
        }.padding(.horizontal, 12)
    }

    private func rows(_ pairs: [(Character, Character)], width: Int) -> some View {
        Grid(alignment: .leading, horizontalSpacing: 14, verticalSpacing: 8) {
            ForEach(Array(stride(from: 0, to: pairs.count, by: width)), id: \.self) { start in
                let chunk = pairs[start..<min(start + width, pairs.count)]
                GridRow {
                    Text("Yours").font(.caption).foregroundStyle(Night.dim)
                    line(chunk, mine: true)
                }
                GridRow {
                    Text("Sent").font(.caption).foregroundStyle(Night.dim)
                    line(chunk, mine: false)
                }.padding(.bottom, 10)
            }
        }.font(.system(.body, design: .monospaced)).fixedSize()
    }

    private func line(_ pairs: ArraySlice<(Character, Character)>, mine: Bool) -> Text {
        pairs.reduce(Text("")) { result, pair in
            let differs = pair.0 != pair.1
            let character = mine ? pair.0 : pair.1
            let token = Text(differs && character == " " ? "␣" : String(character))
                .foregroundColor(differs ? Night.accent : (mine ? Night.dim : .white))
                .bold(differs).strikethrough(mine && differs).underline(!mine && differs)
            return result + token
        }
    }
}
