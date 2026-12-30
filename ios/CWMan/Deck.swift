import SwiftUI

struct Player: View {
    let radio: Radio
    private var audio: Audio { radio.audio }

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1 / 24.0)) { _ in
            let status = audio.status
            VStack(spacing: 10) {
                GeometryReader { geo in
                    Canvas { context, size in
                        let duration = max(audio.duration, 0.1)
                        for i in 0...20 {
                            let x = size.width * CGFloat(i) / 20
                            let major = i.isMultiple(of: 5)
                            let rect = CGRect(x: x, y: major ? 7 : 15, width: 1.4, height: major ? 28 : 12)
                            context.fill(Path(rect), with: .color(major ? Night.dim : Night.line))
                            if major {
                                let value = duration * Double(i) / 20
                                let label = String(format: duration < 5 ? "%.2fs" : "%.1fs", value)
                                context.draw(Text(label).font(.caption2).foregroundColor(Night.dim),
                                             at: CGPoint(x: x, y: 48))
                            }
                        }
                        let head = size.width * CGFloat(status.seconds / duration)
                        context.fill(Path(CGRect(x: head, y: 1, width: 2, height: 36)), with: .color(Night.accent))
                        context.fill(Path(ellipseIn: CGRect(x: head - 2, y: 0, width: 6, height: 6)),
                                     with: .color(Night.accent))
                    }
                    .frame(height: 58).contentShape(Rectangle())
                    .gesture(DragGesture(minimumDistance: 0, coordinateSpace: .local).onChanged { value in
                        audio.seek(value.location.x / max(1, geo.size.width))
                    })
                }.frame(height: 58).padding(.horizontal, 30)
                .accessibilityLabel("Playback position")
                .accessibilityValue("\(Int(status.seconds)) seconds")
                HStack(spacing: 24) {
                    Button { audio.toggle(restart: true) } label: {
                        Image(systemName: "arrow.counterclockwise").frame(width: 48, height: 48)
                            .background(Night.pad, in: Circle())
                    }.accessibilityLabel("Replay")
                    Button { audio.toggle() } label: {
                        Image(systemName: status.playing ? "pause.fill" : "play.fill")
                            .font(.title).frame(width: 68, height: 68).foregroundStyle(Night.background)
                            .background(Night.accent, in: Circle())
                    }.accessibilityLabel(status.playing ? "Pause" : "Play")
                    Button { audio.repeatTrack() } label: {
                        Image(systemName: "repeat").frame(width: 48, height: 48)
                            .foregroundStyle(status.loop ? Night.background : .white)
                            .background(status.loop ? Night.accent : Night.pad, in: Circle())
                    }.accessibilityLabel("Loop").accessibilityValue(status.loop ? "On" : "Off")
                }.foregroundStyle(.white).disabled(audio.loading || audio.duration == 0)
                Tuning(radio: radio)
            }
        }
    }
}

struct Tuning: View {
    let radio: Radio
    var body: some View {
        HStack(spacing: 20) {
            Label("\(Int(radio.speed)) WPM / \(min(Int(radio.speed), radio.settings.effective)) eff", systemImage: "gauge.medium")
            Label("\(radio.settings.pitch) Hz", systemImage: "speaker.wave.2")
        }.font(.footnote).foregroundStyle(Night.dim).monospacedDigit()
    }
}

struct Ring: View {
    let value: Double?
    var body: some View {
        ZStack {
            Circle().stroke(value == 0 ? Night.accent : Night.line,
                            style: StrokeStyle(lineWidth: 1.5, dash: value == 0 ? [2, 3] : []))
            if let value {
                Circle().trim(from: 0, to: value).stroke(value >= 1 ? .white : Night.accent, lineWidth: 1.8)
                    .rotationEffect(.degrees(-90))
                if value >= 1 { badge("checkmark") }
            } else { badge("lock.fill") }
        }.aspectRatio(1, contentMode: .fit)
    }
    private func badge(_ name: String) -> some View {
        Image(systemName: name).font(.system(size: 9)).foregroundStyle(Night.dim)
            .padding(1).background(Night.background)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottomTrailing)
    }
}

struct Deck: View {
    let radio: Radio
    private var single: Bool { radio.singleKey }
    private var rows: [String] {
        var rows = radio.page == .qso ? KeyboardLayout.standard : radio.rows
        if single {
            let extra = (radio.drill?.items ?? []).filter { !rows.joined().contains($0) }.joined()
            for start in stride(from: 0, to: extra.count, by: 10) {
                rows.append(String(extra.dropFirst(start).prefix(10)))
            }
        }
        return rows
    }

    var body: some View {
        VStack(spacing: 1) {
            ForEach(rows, id: \.self) { row in
                GeometryReader { geo in
                    let unit = geo.size.width / 10
                    HStack(spacing: 0) {
                        ForEach(Array(row), id: \.self) { char in
                            letter(String(char), width: unit)
                        }
                    }.frame(maxWidth: .infinity)
                }.frame(height: single ? 49 : 44)
            }
            if single {
                HStack(spacing: 10) {
                    legend("New", 0)
                    legend("Learning", 0.45)
                    legend("Mastered", 1)
                    legend("Locked", nil)
                }.padding(.top, 10)
            } else {
                HStack(spacing: 4) {
                    ForEach(["/", "-", "?", "<", ">"], id: \.self) { symbol in
                        Button(symbol) { radio.type(symbol) }.frame(maxWidth: .infinity, minHeight: 44)
                    }
                    Button("space") { radio.type(" ") }
                        .frame(width: 94, height: 42).background(Night.pad, in: RoundedRectangle(cornerRadius: 9))
                    Button { radio.type("⌫") } label: {
                        Image(systemName: "delete.left").frame(width: 44, height: 44)
                    }.accessibilityLabel("Delete")
                }
            }
        }.padding(.horizontal, 5).foregroundStyle(.white)
    }

    private func legend(_ name: String, _ value: Double?) -> some View {
        HStack(spacing: 4) {
            Ring(value: value).frame(width: 15, height: 15)
            Text(name).font(.caption2)
        }.foregroundStyle(Night.dim)
    }

    private func letter(_ key: String, width: CGFloat) -> some View {
        let progress = radio.drill?.rings[key]
        let locked = single && progress == nil
        return Button { radio.type(key) } label: {
            ZStack {
                if single {
                    Ring(value: progress).frame(width: min(width - 5, 43))
                }
                Text(key).font(.system(size: 17, weight: .medium))
                    .foregroundStyle(locked ? Night.dim.opacity(0.7) : .white)
            }.frame(width: width, height: single ? 49 : 44).contentShape(Rectangle())
        }
        .disabled(locked)
        .accessibilityValue(single ? (progress?.formatted(.percent) ?? "Locked") : "")
    }
}

struct CopyBox: View {
    let radio: Radio
    var body: some View {
        VStack(spacing: 9) {
            Text(radio.copy.isEmpty ? "Type what you hear" : radio.copy)
                .font(radio.copy.isEmpty ? .body : .system(.body, design: .monospaced))
                .foregroundStyle(radio.copy.isEmpty ? Night.dim : .white)
                .multilineTextAlignment(.leading)
                .frame(maxWidth: .infinity, minHeight: 48, alignment: .topLeading)
            Rectangle().fill(Night.dim).frame(height: 1)
            Button("Check my copy") { radio.submit() }.buttonStyle(Primary())
                .disabled(radio.copy.trimmingCharacters(in: .whitespaces).isEmpty)
        }.padding(.horizontal, 16)
    }
}

struct KeyDeck: View {
    let radio: Radio
    var target = ""
    private var keyer: Keyer { radio.keyer }

    var body: some View {
        VStack(spacing: 16) {
            if !target.isEmpty {
                prompt.font(.system(.title2, design: .monospaced)).lineSpacing(6)
            }
            HStack(spacing: 22) {
                if keyer.mode == .straight { pad(.key, "Straight key") }
                else { pad(.dit, "Dit"); pad(.dah, "Dah") }
            }
            if let sent = keyer.decoded {
                Text(sent.text + "\n" + sent.pattern).font(.system(.body, design: .monospaced))
                Text(String(format: "%.1f WPM  ·  %.1f∶1  ·  %.0f%% spacing variation", sent.wpm, sent.ratio, sent.spacing * 100))
                    .font(.footnote).foregroundStyle(Night.dim)
                if !sent.timingOk { Text("Outside tolerance · \(sent.errors.count)").foregroundStyle(Night.accent) }
            } else {
                Text(keyer.mode == .straight ? "Tap for a dit, hold for a dah.\nPause between letters." : "Hold to repeat. Squeeze to alternate.")
                    .foregroundStyle(Night.dim)
            }
            Tuning(radio: radio)
            if !target.isEmpty {
                Button(radio.page == .trainer ? "Check sending" : "Send reply") { radio.submit() }
                    .buttonStyle(Primary()).disabled(!keyer.canSubmit)
            }
            Button("Clear") { keyer.clear() }.frame(minHeight: 44)
        }.padding(.horizontal, 12)
    }

    private var prompt: Text {
        let sent = Array(keyer.decoded?.text ?? "")
        return target.enumerated().reduce(Text("")) { result, pair in
            let (i, char) = pair
            let typed = sent.indices.contains(i)
            let matches = typed && sent[i] == char
            return result + Text(String(char)).foregroundColor(matches ? Night.accent : .white)
                .underline(i == sent.count).strikethrough(typed && !matches)
        }
    }

    private func pad(_ lever: Lever, _ label: String) -> some View {
        let down = keyer.held.contains(lever)
        return ZStack {
            Circle().fill(down ? .white : Night.accent)
            if lever == .key { Image(systemName: "waveform").font(.largeTitle) }
            else { Text(label).font(.title2.weight(.medium)) }
            TouchSurface { down, stamp in keyer.change(lever, down: down, at: stamp) }
        }.foregroundStyle(Night.background)
            .frame(width: 114, height: 114)
            .accessibilityElement(children: .ignore).accessibilityLabel(label).accessibilityAddTraits(.isButton)
    }
}
