import { playbackTime, play, stop, unlock } from "./audio"
import type { Context } from "./context"
import { ask, type Decoded, type Level, type Settings, type Training } from "./engine"
import { mountKey } from "./input"

const icons = {
  speed: "M3 18a10 10 0 1 1 18 0H3Zm9-4 5-6",
  pitch: "M3 10h4l5-5v14l-5-5H3Zm13-2q4 4 0 8m3-11q6 7 0 14",
  restart: "M4 4v6h6M4 10a8.5 8.5 0 1 1 .8 6",
  loop: "M4 11V9q0-3 3-3h13l-3-3m3 3-3 3m3 4v2q0 3-3 3H4l3-3m-3 3 3 3",
  play: "M7 4Q7 2 9 3L21 11Q22 12 21 13L9 21Q7 22 7 20Z",
  pause: "M6 4h4v16H6ZM14 4h4v16h-4Z",
  back: "M9 5h13v14H9l-7-7Zm3 4 6 6m0-6-6 6",
  down: "M6 9l6 6 6-6",
}

function icon(name: keyof typeof icons) {
  const solid = name === "play" || name === "pause"
  return `<svg aria-hidden="true" viewBox="0 0 24 24"><path d="${icons[name]}" ${solid ? 'fill="currentColor" stroke="none"' : ""}/></svg>`
}

function escape(text: string) {
  return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;")
}

function pattern(text: string) {
  return escape(text).replaceAll(".", "·").replaceAll("-", "−")
}

const states = ["New", "Learning", "Mastered", "Locked"]
function state(progress?: number) {
  return progress == null ? 3 : progress === 0 ? 0 : progress < 1 ? 1 : 2
}

function ring(progress?: number) {
  const s = state(progress)
  const stroke = s === 0 ? "var(--accent)" : s === 2 ? "var(--ink)" : "var(--track)"
  const mark = [
    "",
    `<circle cx="20" cy="20" r="18" transform="rotate(-90 20 20)" pathLength="100" stroke-dasharray="${(progress ?? 0) * 100} 100" stroke="var(--accent)"/>`,
    '<path stroke="var(--bg)" stroke-width="8" d="M28 35l6-5"/><path d="M27 33l3 3 6-7"/>',
    '<path stroke="var(--bg)" stroke-width="9" d="M27 35l6-5"/><path stroke="#9296a9" d="M28 32h7v6h-7Zm1 0v-2a2.5 2.5 0 0 1 5 0v2"/>',
  ][s]
  return `<svg aria-hidden="true" viewBox="0 0 40 40" class="tr-ring"><circle cx="20" cy="20" r="18" stroke="${stroke}" ${s === 0 ? 'stroke-dasharray="2 4"' : ""}/>${mark}</svg>`
}

const legend = `<div class="tr-legend">${[0, .55, 1, undefined].map((p, i) => `<span>${ring(p)}${states[i]}</span>`).join("")}</div>`
const rows = ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"]

function shuffle(keys: string) {
  const chars = [...keys]
  for (let i = chars.length - 1; i > 0; --i) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[chars[i], chars[j]] = [chars[j], chars[i]]
  }
  return chars.join("")
}

const player = `<div class="tr-player">
  <div class="tr-ruler"><svg aria-hidden="true" viewBox="0 0 1000 76" preserveAspectRatio="none"></svg>
    <input aria-label="Playback position" type="range" min="0" value="0" step="0.001">
  </div>
  <div class="tr-controls">
    <button data-action="restart" aria-label="Replay from start">${icon("restart")}</button>
    <button data-action="play" aria-label="Play">${icon("play")}</button>
    <button data-action="loop" aria-label="Repeat" aria-pressed="false">${icon("loop")}</button>
  </div></div>`

function ruler(width: number, duration: number) {
  const step = duration < .1 ? .02 : duration < .3 ? .05 : duration < 1 ? .2 : duration < 5 ? 1 : duration < 20 ? 5 : Math.ceil(duration / Math.max(2, Math.floor(width / 46)) / 10) * 10
  const subdivisions = matchMedia("(max-width:760px)").matches ? 5 : 10
  let lines = ""
  for (let i = 0; i * step / subdivisions <= duration + .00001; i++) {
    const time = i * step / subdivisions
    const x = time / duration * 1000
    const major = i % subdivisions === 0
    lines += `<path stroke="${major ? "#a1a4b5" : "#505361"}" vector-effect="non-scaling-stroke" d="M${x} ${major ? 12 : 22}V${major ? 46 : 36}"/>`
    if (major) lines += `<text x="${x}" y="68" text-anchor="middle" fill="currentColor" transform="translate(${x} 0) scale(${1000 / width} 1) translate(${-x} 0)">${time.toFixed(step < .1 ? 2 : step < 1 ? 1 : 0)}s</text>`
  }
  return `${lines}<g fill="var(--accent)"><path d="M-10 1H10L0 10Z"/><path stroke="var(--accent)" stroke-width="2" vector-effect="non-scaling-stroke" d="M0 6V49"/></g>`
}

function mountPlayer(el: HTMLElement, text: string, settings: Settings, onPlay: (first: boolean) => void) {
  const seed = 0
  const notes = ask<[number, number][]>({ ...settings, op: "timeline", text, seed })
  const duration = Math.max(.001, (notes.at(-1)?.[1] ?? 0) / 1000)
  const svg = el.querySelector("svg")!
  const seek = el.querySelector("input")!
  const button = el.querySelector<HTMLButtonElement>('[data-action="play"]')!
  const loop = el.querySelector<HTMLButtonElement>('[data-action="loop"]')!
  let offset = 0, frame = 0, plays = 0
  let playing = false
  seek.max = String(duration)

  function position(time: number) {
    offset = Math.min(time, duration)
    seek.value = String(offset)
    svg.querySelector("g")?.setAttribute("transform", `translate(${offset / duration * 1000} 0)`)
  }
  const observer = new ResizeObserver(() => {
    svg.innerHTML = ruler(Math.max(1, svg.clientWidth), duration)
    position(offset)
  })
  observer.observe(svg)

  function pause() {
    playing = false
    cancelAnimationFrame(frame)
    stop()
    button.innerHTML = icon("play")
    button.ariaLabel = "Play"
  }

  function begin() {
    pause()
    unlock()
    if (offset >= duration) offset = 0
    if (!plays || !offset) onPlay(plays++ === 0)
    playing = true
    button.innerHTML = icon("pause")
    button.ariaLabel = "Pause"
    function tick() {
      position(playbackTime())
      frame = requestAnimationFrame(tick)
    }
    play(text, settings, seed, () => {
      if (!playing) return
      pause()
      position(duration)
      if (loop.ariaPressed === "true") begin()
    }, offset)
    tick()
  }

  button.onclick = () => playing ? pause() : begin()
  el.querySelector<HTMLButtonElement>('[data-action="restart"]')!.onclick = () => {
    position(0)
    begin()
  }
  loop.onclick = () => { loop.ariaPressed = String(loop.ariaPressed !== "true") }
  seek.oninput = () => {
    position(seek.valueAsNumber)
    if (playing) begin()
  }
  function pauseForDialog(event: FocusEvent) {
    if (playing && (event.target as Element).closest("dialog")) pause()
  }
  document.addEventListener("focusin", pauseForDialog)
  return {
    begin,
    reveal() { pause(); position(duration) },
    destroy() {
      document.removeEventListener("focusin", pauseForDialog)
      observer.disconnect()
      pause()
    },
  }
}

type Mode = "receive" | "send" | "playground"

export function mount(root: HTMLElement, ctx: Context): () => void {
  const levels = ask<Level[]>({ op: "curriculum", koch: ctx.settings.koch })
  if (!levels[ctx.level]) ctx.level = 0
  const screen = document.createElement("section")
  screen.className = "cw-trainer"
  root.replaceChildren(screen)
  const get = <T extends Element = HTMLElement>(selector: string) => screen.querySelector<T>(selector)!
  const action = (name: string) => get<HTMLButtonElement>(`[data-action="${name}"]`)
  let mode: Mode = "receive"
  let round: Training
  let result: Training | undefined
  let playback: ReturnType<typeof mountPlayer> | undefined
  let key: ReturnType<typeof mountKey> | undefined
  let started = 0, hints = 0, replays = 0
  let layout: string[]
  let typed = false

  function train(answer?: string, timingOk?: boolean) {
    const response = ask<Training>({
      op: "train", koch: ctx.settings.koch, level: ctx.level, seed: Math.floor(Math.random() * 2 ** 32),
      now: Date.now(), wpm: ctx.settings.wpm, direction: mode, progress: ctx.progress,
      ...(answer === undefined ? {} : { session: round.session, answer, timingOk }),
      elapsed: answer === undefined ? 0 : Math.round(performance.now() - started), hints, replays,
    })
    ctx.progress = response.progress
    ctx.save()
    return response
  }

  function settings(): Settings {
    const wpm = mode === "playground" ? ctx.settings.wpm : round.wpm
    return { ...ctx.settings, air: false, wpm, effective: Math.min(ctx.settings.effective, wpm) }
  }

  function start(next: Mode, index = ctx.level) {
    mode = next
    ctx.level = index
    hints = replays = 0
    if (mode !== "playground") round = train()
    render()
  }

  function title() {
    const level = levels[ctx.level]
    const heading = mode === "playground" ? "Playground" : `${mode === "send" ? "Send · " : ""}Level ${ctx.level + 1}`
    let subtitle = escape(level.title)
    if (mode === "playground") subtitle = "Free sending practice"
    else if (level.challenge) subtitle = `Challenge · <strong>${(result ?? round).mistakes} / 3 mistakes</strong>`
    else if (["letters", "numbers", "punctuation", "prosigns"].includes(level.kind)) {
      const previous = new Set(levels.slice(0, ctx.level).flatMap(l => l.items))
      const fresh = level.items.filter(item => !previous.has(item))
      if (fresh.length && fresh.length <= 5) {
        subtitle = `New this level: <strong>${escape(new Intl.ListFormat("en-GB").format(fresh))}</strong>`
      }
    }
    return `<div class="tr-title"><h1><button data-action="levels" aria-haspopup="dialog">${heading}${icon("down")}</button></h1><p>${subtitle}</p></div>`
  }

  function tools() {
    const { wpm, effective, pitch } = settings()
    const challenge = levels[ctx.level].challenge && mode !== "playground"
    const hint = mode === "receive" && !challenge
    return `<div class="tr-tuning"><span>${icon("speed")}${wpm} WPM / ${effective} eff</span><span>${icon("pitch")}${pitch} Hz</span></div>
      <div class="tr-actions">
        ${hint ? '<button data-action="hint">Hint</button>' : ""}
        ${challenge && levels[ctx.level + 1] ? '<button data-action="skip">Skip challenge</button>' : ""}
        ${mode !== "receive" ? '<button data-action="receive">Receive</button>' : ""}
        ${mode !== "send" ? '<button data-action="send">Send</button>' : ""}
        ${mode !== "playground" ? '<button data-action="playground">Playground</button><button data-action="stats">Stats</button>' : ""}
      </div>`
  }

  function shortcuts() {
    const shortcuts = result ? [["Enter", action("next").textContent!]] : mode !== "receive"
      ? ctx.settings.mode === "straight" ? [["Space", "Straight key"]] : [["←", "Dit"], ["→", "Dah"]]
      : typed ? [["Alt + P", "Play or pause"], ["Enter", "Check copy"]]
      : [["Space", "Play or pause"], ["A–Z", "Letter"], ["0–9", "Number"], ["Enter", "Next character"]]
    return `<div class="tr-shortcuts">${shortcuts.map(([key, label]) => `<span><kbd>${key}</kbd>${label}</span>`).join("")}</div>`
  }

  function keyboard() {
    const keys = layout.map(row => {
      const buttons = [...row].map(c => {
        const progress = round.rings[c]
        const s = state(progress)
        const attrs = typed ? "" : `class="${states[s].toLowerCase()}" aria-label="${escape(c)}, ${states[s].toLowerCase()}" ${s === 3 ? "disabled" : ""}`
        const help = hints >= 2 && (typed || s !== 3)
          ? `<small>${pattern(ask<string>({ op: "encode", text: c }))}</small>` : ""
        return `<button data-key="${escape(c)}" ${attrs}>${typed ? "" : ring(progress)}${escape(c)}${help}</button>`
      })
      return `<div class="tr-row">${buttons.join("")}</div>`
    }).join("")
    return typed ? `${keys}<div class="tr-row"><button data-key=" ">space</button><button data-key="Backspace" aria-label="Delete">${icon("back")}</button></div>` : keys + legend
  }

  function receive() {
    const extra = [...new Set(round.items.join("").replace(/[A-Z0-9 ]/g, ""))].join("")
    const letters = ctx.settings.shuffle ? shuffle(rows.slice(1).join("")) : rows.slice(1).join("")
    layout = [ctx.settings.shuffle ? shuffle(rows[0]) : rows[0], letters.slice(0, 10), letters.slice(10, 19), letters.slice(19)]
    if (extra) layout.push(...extra.match(/.{1,10}/g)!)
    return `<div class="tr-feedback" aria-live="polite">What did you hear?</div>
      ${typed ? `<div class="tr-entry"><textarea aria-label="Your copy" placeholder="Type what you hear" autocapitalize="characters" spellcheck="false" inputmode="none" maxlength="256"></textarea>
        <button class="primary" data-action="check" disabled>Check copy</button></div>` : ""}
      <div class="tr-keyboard">${keyboard()}</div>`
  }

  function send() {
    return `${mode === "send" ? `<p>Send this</p><div class="tr-script"></div>` : ""}
      <div class="tr-decoded" aria-live="polite"></div>
      <div class="tr-feedback" aria-live="polite"><button data-action="clear">Clear</button>
      ${mode === "send" ? '<button data-action="check" class="primary" disabled>Check sending</button>' : ""}</div>`
  }

  function update(decoded?: Decoded, checked = false) {
    const { text = "", pattern: marks = "", errors = [] } = decoded ?? {}
    if (mode === "send") {
      const exact = marks === round.pattern && !!text
      get(".tr-script").innerHTML = [...round.target].map((c, i) => {
        if (exact || c === text[i]) return `<ins>${escape(c)}</ins>`
        if (i < text.length || checked) return `<del>${escape(c)}</del>`
        return escape(c)
      }).join("")
      action("check").disabled = !text && !marks
    }
    if (!decoded || (!text && !marks)) {
      get(".tr-decoded").textContent = ctx.settings.mode === "straight" ? "Tap for a dit, hold for a dah. Pause between letters." : "Use the left paddle for a dit and the right for a dah."
      return
    }
    let index = 0
    const timingErrors = new Set(errors)
    const marked = [...marks].map((c, i) => {
      const mistimed = /[.-]/.test(c) && timingErrors.has(index++)
      return mistimed || (checked && round.pattern[i] !== c) ? `<del>${pattern(c)}</del>` : pattern(c)
    }).join("")
    get(".tr-decoded").innerHTML = `${checked ? `<p>Correct pattern</p><div>${pattern(round.pattern)}</div>` : ""}
      <p>Yours ${escape(text)}</p><div>${marked}</div>
      <p>${decoded.wpm.toFixed(1)} WPM · Ratio ${decoded.ratio.toFixed(1)} · Spacing variation ${Math.round(decoded.spacing * 100)}%</p>
      ${decoded.timingOk ? "" : "<p>Check your timing</p>"}`
  }

  function cleanup() {
    playback?.destroy()
    playback = undefined
    key?.destroy()
    key = undefined
  }

  function render() {
    cleanup()
    result = undefined
    hints = replays = 0
    typed = mode === "receive" && round.items.some(i => i.length > 1)
    screen.dataset.mode = mode
    screen.classList.toggle("tr-typed", typed)
    screen.innerHTML = `<div class="tr-split">
      <div class="tr-stage">${title()}${mode === "receive" ? player : '<div class="tr-instrument"></div>'}${tools()}</div>
      <div class="tr-work">${mode === "receive" ? receive() : send()}</div>
      </div>${shortcuts()}<dialog aria-labelledby="tr-dialog-heading"></dialog>`
    if (mode === "receive") {
      playback = mountPlayer(get(".tr-player"), round.target, settings(), first => {
        if (first) started = performance.now()
        else replays++
      })
      if (typed) {
        const copy = get<HTMLTextAreaElement>("textarea")
        copy.oninput = () => { action("check").disabled = !copy.value.trim() }
      }
    } else {
      update()
      key = mountKey(get(".tr-instrument"), settings(), update)
    }
    started = performance.now()
  }

  function hint() {
    if (result || levels[ctx.level].challenge || hints >= 3) return
    hints++
    action("hint").disabled = hints === 3
    if (hints === 2) get(".tr-keyboard").innerHTML = keyboard()
    get(".tr-feedback").innerHTML = `<strong>${hints === 3 ? escape(round.target) + "  " : ""}${pattern(round.pattern)}</strong>`
  }

  function guess(answer: string, timingOk?: boolean) {
    if (result || mode === "playground") return
    playback?.reveal()
    result = train(answer, timingOk)
    const { complete, failed, correct } = result
    const label = failed ? "Retry challenge" : !complete ? "Next" : ctx.level + 1 < levels.length ? "Next level" : "Practise again"
    const outcome = failed ? "Challenge failed" : complete ? "Level complete" : ""
    get(".tr-title").outerHTML = title()
    if (action("hint")) action("hint").disabled = true
    if (complete) action("skip")?.remove()
    if (mode === "send") {
      key?.destroy()
      key = undefined
      get(".tr-instrument").remove()
    } else if (typed) {
      get(".tr-entry").remove()
      get(".tr-keyboard").remove()
    } else {
      if (hints >= 2) screen.querySelectorAll(".tr-row small").forEach(label => label.remove())
      for (const btn of screen.querySelectorAll<HTMLButtonElement>("[data-key]")) {
        const c = btn.dataset.key!
        if (c === round.target) {
          btn.classList.add("correct")
          btn.ariaLabel = `${c}, correct answer`
        } else if (c === answer) {
          btn.classList.add("chosen")
          btn.ariaLabel = `${c}, your choice, incorrect`
        }
      }
    }
    const choice = mode === "send" ? (correct ? "✓ Correct" : "× Try again") :
      `${correct ? "" : `<span>× You chose ${escape(answer)}</span>`}<strong>✓ Correct: ${escape(round.target)} ${pattern(round.pattern)}</strong>`
    get(".tr-feedback").innerHTML = `${choice}${outcome ? `<strong>${outcome}</strong>` : ""}
      <button data-action="next">${label}</button>
      ${complete && levels[ctx.level].kind === "callsigns" ? '<button data-action="answer">Answer a CQ</button>' : ""}`
    if (typed || mode === "send") get(".tr-shortcuts").outerHTML = shortcuts()
  }

  function next() {
    if (!result) return
    if (result.failed || result.complete) {
      start(mode, result.complete && levels[ctx.level + 1] ? ctx.level + 1 : ctx.level)
    } else {
      round = result
      render()
    }
    playback?.begin()
  }

  function press(c: string) {
    if (result || mode !== "receive") return
    if (!typed) {
      if (Object.hasOwn(round.rings, c)) guess(c)
      return
    }
    const copy = get<HTMLTextAreaElement>("textarea")
    const end = copy.selectionEnd
    const start = copy.selectionStart
    const remove = c === "Backspace"
    if (!remove && end === start && copy.value.length >= copy.maxLength) return
    copy.setRangeText(remove ? "" : c, remove && start === end ? Math.max(0, start - 1) : start, end, "end")
    copy.focus({ preventScroll: true })
    copy.dispatchEvent(new Event("input"))
    if (copy.selectionEnd === copy.value.length) copy.scrollTop = copy.scrollHeight
  }

  function check() {
    if (result) return
    if (key && mode === "send") {
      const decoded = key.flush()
      if (decoded.text || decoded.pattern) {
        update(decoded, true)
        guess(decoded.text, decoded.timingOk)
      }
    } else if (typed) {
      const value = get<HTMLTextAreaElement>("textarea").value.trim().toUpperCase().replace(/\s+/g, " ")
      if (value) guess(value)
    }
  }

  function dialog(picker: boolean) {
    const box = get<HTMLDialogElement>("dialog")
    const { hits, attempts, rings } = result ?? round
    const accuracy = attempts ? Math.round(hits / attempts * 100) : 0
    const heading = picker ? "Choose level" : "Stats"
    const content = picker
      ? `<select aria-label="Level">${levels.map((level, i) =>
          `<option value="${i}" ${i === ctx.level ? "selected" : ""}>${i + 1} · ${escape(level.title)}</option>`).join("")}</select>
          <button class="primary" data-action="start">Start level</button>`
      : `<p>All practice · ${hits} / ${attempts} correct · ${accuracy}%</p>
         <h3>Level ${ctx.level + 1} · ${mode === "receive" ? "Receive" : "Send"}</h3>
         <div class="tr-stats">${Object.entries(rings).map(([item, value]) =>
           `<span>${ring(value)}${escape(item)} · ${Math.round(value * 100)}%</span>`).join("")}</div>`
    box.innerHTML = `<h2 id="tr-dialog-heading">${heading}</h2>${content}<button data-action="close">Close</button>`
    box.showModal()
  }

  screen.onclick = event => {
    const button = (event.target as Element).closest("button")
    if (!button || button.disabled) return
    const name = button.dataset.action
    if (button.dataset.key) press(button.dataset.key)
    switch (name) {
      case "hint": hint(); break
      case "next": next(); break
      case "answer": ctx.settings.preset = "answer"; ctx.save(); ctx.navigate("qso"); break
      case "check": check(); break
      case "clear": key?.clear(); update(); button.blur(); break
      case "levels": case "stats": dialog(name === "levels"); break
      case "close": get<HTMLDialogElement>("dialog").close(); break
      case "start": start(mode === "playground" ? "receive" : mode, Number(get<HTMLSelectElement>("select").value)); break
      case "skip": start(mode, ctx.level + 1); break
      case "receive": case "send": case "playground": start(name); break
    }
  }

  function keydown(event: KeyboardEvent) {
    if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.isComposing || document.querySelector("dialog[open]")) return
    const target = event.target as HTMLElement
    if (target !== document.body && !screen.contains(target) && !target.matches("button")) return
    if (target.matches("select") || (target.matches("input") && event.key !== "Enter" && event.key !== " ")) return
    if (target.matches("button:focus-visible") && !target.dataset.key && !target.closest(".tr-controls") && [" ", "Enter"].includes(event.key)) return
    if (event.key === "Enter") {
      event.preventDefault()
      if (!event.repeat) {
        if (result) next()
        else check()
      }
      return
    }
    if (mode !== "receive") return
    if ((event.altKey && event.code === "KeyP") || (event.key === " " && (!typed || result))) {
      event.preventDefault()
      if (!event.repeat) action("play").click()
      return
    }
    if (event.altKey || result || target.matches("textarea")) return
    if (event.key.length === 1 || (event.key === "Backspace" && typed)) {
      event.preventDefault()
      if (!event.repeat) press(event.key === "Backspace" ? event.key : event.key.toUpperCase())
    }
  }

  start("receive")
  if (document.activeElement instanceof HTMLButtonElement) document.activeElement.blur()
  window.addEventListener("keydown", keydown)
  return () => {
    window.removeEventListener("keydown", keydown)
    cleanup()
    screen.remove()
  }
}
