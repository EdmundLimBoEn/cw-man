import { playbackTime, play, stop } from "./audio"
import type { Context } from "./context"
import { ask, type Contact, type Decoded, type Settings } from "./engine"
import { mountKey } from "./input"

const presets = {
  pota: "POTA", sota: "SOTA", ragchew: "Ragchew", contest: "Contest",
  skcc: "SKCC", sg20: "Singapore · 20 m",
}
const requests = {
  repeat: "AGN · Repeat", slower: "QRS · Slower", double: "QSZ · Send twice", call: "RPT CALL · Call sign",
}
type Action = keyof typeof requests | "start" | "check" | "send"

const icons = {
  speed: "M3 18a10 10 0 1 1 18 0H3Zm9-4 5-6",
  pitch: "M3 10h4l5-5v14l-5-5H3Zm13-2q4 4 0 8m3-11q6 7 0 14",
  restart: "M4 4v6h6M4 10a8.5 8.5 0 1 1 .8 6",
  loop: "M4 11V9q0-3 3-3h13l-3-3m3 3-3 3m3 4v2q0 3-3 3H4l3-3m-3 3 3 3",
  play: "M7 4Q7 2 9 3L21 11Q22 12 21 13L9 21Q7 22 7 20Z",
  pause: "M6 4h4v16H6ZM14 4h4v16h-4Z",
  back: "M9 5h13v14H9l-7-7Zm3 4 6 6m0-6-6 6",
  lock: "M5 10h14v11H5ZM8 10V7a4 4 0 0 1 8 0v3m-4 4v3",
}

function icon(name: keyof typeof icons) {
  const solid = name === "play" || name === "pause"
  return `<svg aria-hidden="true" viewBox="0 0 24 24" fill="${solid ? "currentColor" : "none"}"
    stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${icons[name]}"/></svg>`
}

const player = `<div class="q-player">
  <div class="q-ruler"><div></div><i></i><input type="range" aria-label="Playback position" min="0" step="0.1" value="0"></div>
  <div class="q-controls">
    <button aria-label="Replay from start">${icon("restart")}</button>
    <button aria-label="Play">${icon("play")}</button>
    <button aria-label="Repeat" aria-pressed="false">${icon("loop")}</button>
  </div>
</div>`

function playback(root: HTMLElement, text: string, settings: Settings, seed: number) {
  const ruler = root.querySelector<HTMLElement>(".q-ruler")!
  const scale = ruler.querySelector("div")!
  const head = ruler.querySelector("i")!
  const seek = ruler.querySelector("input")!
  const [restart, toggle, loop] = root.querySelectorAll<HTMLButtonElement>(".q-controls button")
  const marks = ask<number[][]>({ ...settings, op: "timeline", text, seed })
  const duration = (marks.at(-1)?.[1] || 1) / 1000
  seek.max = String(duration)
  let offset = 0, frame = 0
  function position(t: number) {
    offset = Math.min(duration, Math.max(0, t))
    head.style.left = offset / duration * 100 + "%"
    seek.value = String(offset)
  }
  const resize = new ResizeObserver(() => {
    const count = Math.max(2, Math.floor(ruler.clientWidth / 50))
    const step = [0.5, 1, 2, 5, 10, 15, 20, 30, 60, 120].find(s => duration / s <= count) ?? 300
    scale.replaceChildren()
    for (let i = 0; i * step / 10 <= duration; i++) {
      const tick = document.createElement("span")
      tick.style.left = i * step * 10 / duration + "%"
      if (i % 10 === 0) tick.textContent = i * step / 10 + "s"
      scale.append(tick)
    }
  })
  resize.observe(ruler)

  function pause() {
    cancelAnimationFrame(frame)
    frame = 0
    stop()
    toggle.innerHTML = icon("play")
    toggle.ariaLabel = "Play"
  }
  function tick() {
    position(playbackTime())
    frame = requestAnimationFrame(tick)
  }
  function start(t: number) {
    pause()
    if (t >= duration) t = 0
    play(text, settings, seed, () => {
      pause()
      position(duration)
      if (loop.ariaPressed === "true") start(0)
    }, t)
    toggle.innerHTML = icon("pause")
    toggle.ariaLabel = "Pause"
    tick()
  }
  restart.onclick = () => start(0)
  toggle.onclick = () => frame ? pause() : start(offset)
  loop.onclick = () => { loop.ariaPressed = String(loop.ariaPressed !== "true") }
  seek.oninput = () => position(seek.valueAsNumber)
  let resume = false
  seek.onpointerdown = () => {
    resume = !!frame
    if (resume) pause()
  }
  seek.onchange = () => { if (frame) start(offset) }
  seek.onpointerup = seek.onpointercancel = () => {
    if (resume) start(offset)
    resume = false
  }
  return { toggle, pause, destroy() { resize.disconnect(); pause() } }
}

function proof(root: HTMLElement, { yours, sent }: Contact) {
  const measure = document.createElement("span")
  measure.className = "q-measure"
  root.append(measure)
  const rows = document.createElement("div")
  root.append(rows)
  let last = 0
  const observer = new ResizeObserver(() => {
    const mobile = root.clientWidth <= 600
    const width = measure.getBoundingClientRect().width
    const limit = Math.max(1, Math.min(mobile ? 22 : 32, Math.floor((root.clientWidth - 72) / width)))
    if (last === limit) return
    last = limit
    rows.replaceChildren()
    for (let start = 0; start < sent.length;) {
      let end = Math.min(start + limit, sent.length)
      if (end < sent.length) {
        while (end > start && !(sent[end] === " " && yours[end] === " ")) end--
        if (end === start) end += limit
      }
      for (const mine of [true, false]) {
        const label = document.createElement("small")
        label.textContent = mine ? "Yours" : "Sent"
        const line = document.createElement("div")
        for (let i = start; i < end; i++) {
          const c = mine ? yours[i] : sent[i]
          if (yours[i] === sent[i]) line.append(c)
          else {
            const mark = document.createElement(mine ? "del" : "ins")
            mark.textContent = c === " " ? "␣" : c
            line.append(mark)
          }
        }
        rows.append(label, line)
      }
      start = end + Number(sent[end] === " " && yours[end] === " ")
    }
  })
  observer.observe(root)
  return () => observer.disconnect()
}

function keyboard(root: HTMLElement, input: HTMLTextAreaElement) {
  const mobile = matchMedia("(max-width: 760px)")
  const mode = () => { input.inputMode = mobile.matches ? "none" : "text" }
  mode()
  mobile.addEventListener("change", mode)
  function edit(key: string) {
    let a = input.selectionStart
    const b = input.selectionEnd
    if (key === "_" && a === b) a = Math.max(0, a - 1)
    if (key !== "_" && a === b && input.value.length >= input.maxLength) return
    input.setRangeText(key === "_" ? "" : key, a, b, "end")
    input.focus({ preventScroll: true })
    input.dispatchEvent(new Event("input"))
    if (input.selectionEnd === input.value.length) input.scrollTop = input.scrollHeight
  }
  for (const row of ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM", "/- _"]) {
    const keys = document.createElement("div")
    for (const c of row) {
      const key = document.createElement("button")
      key.tabIndex = -1
      if (c === "_") {
        key.innerHTML = icon("back")
        key.ariaLabel = "Delete"
      } else key.textContent = c === " " ? "space" : c
      key.onmousedown = e => e.preventDefault()
      key.onclick = () => edit(c)
      keys.append(key)
    }
    root.append(keys)
  }
  return () => mobile.removeEventListener("change", mode)
}

const tuning = `<button class="q-tuning" aria-label="Audio settings">
  <span>${icon("speed")}<span></span></span><span>${icon("pitch")}<span></span></span>
</button>`
function setup(presets: Record<string,string>) {return `<div class="q-setup">
  <select aria-label="QSO preset">${Object.entries(presets).map(([id, name]) => `<option value="${id}">${name}</option>`).join("")}</select>
  <select aria-label="Band conditions"><option value="clean">Clean</option><option value="air">On air</option></select>
</div>`}
const recovery = `<select class="q-request" aria-label="Ask for a repeat">
  <option value="">Ask for…</option>
  ${Object.entries(requests).map(([id, label]) => `<option value="${id}">${label}</option>`).join("")}
</select>`

function highlight(script: HTMLElement, hint: HTMLElement, reply: string, text: string) {
  const typed = text.replaceAll(" ", "")
  let i = 0, n = 0
  while (i < reply.length) {
    if (reply[i] !== " ") {
      if (reply[i] !== typed[n]) break
      n++
    }
    i++
  }
  const prefix = document.createElement("span")
  prefix.textContent = reply.slice(0, i)
  const active = document.createElement("b")
  active.textContent = reply[i] || ""
  script.replaceChildren(prefix, active, reply.slice(i + 1))
  if (n < typed.length) hint.textContent = "Check your keying"
  else if (!reply.startsWith(text)) hint.textContent = "Check word spacing"
  else if (reply[i]) hint.textContent = `${reply[i]}   ${ask<string>({ op: "encode", text: reply[i] })}`
  else hint.textContent = "Ready to send"
}

export function mount(root: HTMLElement, ctx: Context): () => void {
  const screen = document.createElement("section")
  screen.className = "qso"
  root.replaceChildren(screen)
  const get = <T extends HTMLElement = HTMLElement>(selector: string) => screen.querySelector<T>(selector)!
  const settings = ctx.settings
  const available = ask<boolean>({op:"canAnswer",progress:ctx.progress}) ? {...presets,answer:"Answer a CQ"} : presets
  if (!Object.hasOwn(available, settings.preset)) settings.preset = "pota"
  let seed = !settings.air && settings.preset === "pota" ? 0 : newSeed()
  let contact: Contact
  let copy = ""
  let audio: ReturnType<typeof playback> | undefined
  let key: ReturnType<typeof mountKey> | undefined
  let cleanup: (() => void) | undefined

  function reset() {
    audio?.destroy()
    audio = undefined
    key?.destroy()
    key = undefined
    cleanup?.()
    cleanup = undefined
    stop()
  }

  function newSeed() {
    return crypto.getRandomValues(new Uint32Array(1))[0] || 1
  }

  function next() {
    seed = newSeed()
    copy = ""
    request("start")
  }

  function opening(speed: Settings, answering = false) {
    reset()
    const { call } = settings
    screen.dataset.phase = "opening"
    screen.innerHTML = `<div class="q-split">
      <div class="q-stage"><div class="q-title"><h1>POTA contact</h1><p></p></div>${player}</div>
      <div class="q-work"><button class="primary"></button></div>
    </div>`
    get("p").textContent = answering ? `Sending ${call}` : "Listen for the CQ call"
    const button = get(".primary")
    button.textContent = answering ? "Continue to reply" : `Send ${call}`
    button.onclick = () => answering ? render() : opening({ ...speed, air: false }, true)
    const cq = `CQ POTA CQ POTA DE ${contact.partner} ${contact.partner} K`
    audio = playback(screen, answering ? call : cq, speed, seed)
    audio.toggle.click()
  }

  function request(action: Action, text = "") {
    try {
      const previous = action === "start" ? undefined : contact
      contact = ask<Contact>({ ...settings, op: "qso", action, seed, state: previous?.state, text })
      if (previous?.rx !== contact.rx || previous?.phase === "send") copy = ""
      render()
      if (action !== "start" && (contact.phase === "receive" || contact.phase === "done")) audio?.toggle.click()
    } catch (error) {
      reset()
      screen.innerHTML = '<div class="q-error"><p role="alert"></p><button class="primary">Settings</button></div>'
      get("p").textContent = (error as Error).message
      get("button").onclick = () => ctx.navigate("settings")
    }
  }

  function render() {
    reset()
    const { phase, rx, tx, partner, accuracy, feedback, wpm } = contact
    const sample = !settings.air && seed === 0 && settings.preset === "pota" && partner === "VK3ALT/P" &&
      rx === `${settings.call} DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK`
    const speed = { ...settings, wpm, effective: Math.min(wpm, settings.effective),
      band: settings.preset === "sg20" ? 20 : settings.band }
    screen.dataset.phase = phase
    screen.innerHTML = `<div class="q-split">
      <div class="q-stage"><div class="q-title"><h1></h1><p></p></div></div>
      <div class="q-work"></div>
    </div><div class="q-shortcuts"></div>`
    const stage = get(".q-stage"), work = get(".q-work")
    function title(heading: string, detail: string) {
      get("h1").textContent = heading
      get(".q-title p").textContent = detail
    }
    function bar(...items: [string, string][]) {
      get(".q-shortcuts").innerHTML = items.map(([k, action]) => `<span><kbd>${k}</kbd>${action}</span>`).join("")
    }
    function playTurn() {
      audio = playback(screen, rx, speed, seed)
      const controls = screen.querySelectorAll<HTMLButtonElement>(".q-controls button")
      controls.forEach(button => button.addEventListener("click", () => {
        if (phase === "receive") get("textarea").focus({ preventScroll: true })
      }))
    }

    if (phase === "receive") {
      title("Receiving", sample ? "Copy the POTA activator’s reply" : "Copy what you hear")
      stage.insertAdjacentHTML("beforeend", `${setup(available)}${player}<div class="q-options">${tuning}${recovery}</div>`)
      const [preset, conditions] = screen.querySelectorAll<HTMLSelectElement>(".q-setup select")
      preset.value = settings.preset
      conditions.value = settings.air ? "air" : "clean"
      preset.onchange = () => {
        settings.preset = preset.value
        ctx.save()
        next()
      }
      conditions.onchange = () => {
        settings.air = conditions.value === "air"
        ctx.save()
        if (settings.air && seed === 0) next()
        else render()
      }
      work.innerHTML = `<h2>Your copy</h2>
        <textarea aria-label="Your copy" spellcheck="false" maxlength="512" autocapitalize="characters"
          autocomplete="off" autocorrect="off" placeholder="Type what you hear"></textarea>
        <div class="q-actions">
          ${sample ? '<button class="q-link q-example">Use example</button>' : ""}
          <button class="primary">${icon("lock")}Check my copy</button>
        </div>`
      screen.insertAdjacentHTML("beforeend", '<div class="q-keyboard"></div>')
      const input = get("textarea") as HTMLTextAreaElement
      const check = get<HTMLButtonElement>(".primary")
      cleanup = keyboard(get(".q-keyboard"), input)
      input.value = copy
      function changed() {
        copy = input.value
        check.disabled = !copy.trim()
        check.title = check.disabled ? "Type your copy first" : ""
      }
      input.oninput = changed
      changed()
      check.onclick = () => request("check", copy.trim().replace(/\s+/g, " ").replace(/[^ -~]/gu, "#").toUpperCase())
      if (sample) {
        const intro = document.createElement("button")
        intro.className = "q-link"
        intro.textContent = "Replay opening"
        intro.onclick = () => opening(speed)
        get(".q-setup").append(intro)
        get(".q-example").onclick = () => {
          input.value = `${settings.call} DE VK3AIT/P UR 597 579 IN AU-0123 NAME PETE BK`
          changed()
          input.focus({ preventScroll: true })
        }
      }
      playTurn()
      bar(["Alt + P", "Play or pause"], ["Enter", "Check copy"])
      input.onkeydown = e => {
        if (e.key === "Enter" && !e.isComposing) {
          e.preventDefault()
          if (!e.repeat) check.click()
        }
      }
      input.focus({ preventScroll: true })
    } else if (phase === "checked") {
      title(contact.yours === contact.sent ? "Perfect copy" : "Copy checked",
        sample ? "Pete at AU-0123, simulated POTA contact" : partner)
      const summary = document.createElement("p")
      summary.className = "q-summary"
      summary.textContent = `${Math.round(accuracy)}%${feedback ? " · " + feedback : ""}`
      get(".q-title").append(summary)
      stage.insertAdjacentHTML("beforeend", player)
      work.innerHTML = `<div class="q-proof"></div><div class="q-actions">${recovery}
        <button class="primary">Send your reply</button></div>`
      cleanup = proof(get(".q-proof"), contact)
      get(".primary").onclick = () => request("send")
      playTurn()
      bar(["Space", "Replay or pause"], ["Enter", "Send your reply"])
    } else if (phase === "send") {
      title("Send your reply", `${settings.call} to ${partner}`)
      stage.insertAdjacentHTML("beforeend", `<div class="q-instrument"><div class="q-key"></div><p class="q-hint"></p></div>${tuning}`)
      const straight = settings.mode === "straight"
      work.innerHTML = `<h2>Key the highlighted character</h2>
        <div class="q-script"></div>
        <p class="q-instruction">${straight ? "Tap for a dit, hold for a dah." : "Use the left paddle for dits and the right for dahs."} Pause between letters.</p>
        <div class="q-live" aria-live="polite"><div></div><p></p></div>
        <div class="q-actions">
          <button class="q-link q-auto">Send automatically</button>
          <button class="q-link q-clear">Clear</button>
          <button class="primary">Send</button>
        </div>`
      bar(straight ? ["Space", "Straight key"] : ["← / →", "Paddles"], ["Enter", "Send"])
      const submit = get<HTMLButtonElement>(".primary")
      const clear = get<HTMLButtonElement>(".q-clear")
      const auto = get<HTMLButtonElement>(".q-auto")
      auto.hidden = settings.air
      function update(decoded?: Decoded) {
        const text = decoded?.text ?? ""
        highlight(get(".q-script"), get(".q-hint"), tx, text)
        const live = get(".q-live div")
        live.textContent = text
        live.scrollLeft = live.scrollWidth
        get(".q-live p").textContent = decoded?.pattern
          ? `${decoded.pattern.split(" ").at(-1)} · ${Math.round(decoded.wpm)} WPM · ${decoded.timingOk ? "Good timing" : "Check timing"}`
          : feedback
        clear.disabled = !decoded?.pattern
        submit.disabled = clear.disabled || text.length > 512
      }
      key = mountKey(get(".q-key"), speed, update)
      update()
      clear.onclick = () => { key?.clear(); update(); clear.blur() }
      submit.onclick = () => {
        const text = key?.flush().text
        if (text?.trim()) request("send", text)
      }
      auto.onclick = () => {
        key?.destroy()
        key = undefined
        get(".q-instrument").textContent = "Sending reply"
        get(".q-script").textContent = tx
        get(".q-live").hidden = true
        get(".q-instruction").hidden = true
        submit.hidden = clear.hidden = true
        auto.textContent = "Cancel"
        auto.onclick = render
        bar()
        play(tx, { ...speed, air: false }, seed, () => request("send", tx))
      }
    } else {
      title("Contact complete", `${partner} to ${settings.call}`)
      if (rx) {
        stage.insertAdjacentHTML("beforeend", player)
        playTurn()
      }
      work.innerHTML = '<div class="q-script"></div><button class="primary">Practise again</button>'
      get(".q-script").textContent = rx || feedback
      get(".primary").onclick = next
      bar(["Enter", "Practise again"])
    }

    const tune = screen.querySelector<HTMLButtonElement>(".q-tuning")
    if (tune) {
      const [rate, pitch] = tune.querySelectorAll("span > span")
      rate.textContent = `${speed.wpm} WPM / ${speed.effective} eff`
      pitch.textContent = `${speed.pitch} Hz`
      tune.onclick = () => ctx.navigate("settings")
    }
    const repeat = screen.querySelector<HTMLSelectElement>(".q-request")
    if (repeat) repeat.onchange = () => {
      if (Object.hasOwn(requests, repeat.value)) request(repeat.value as keyof typeof requests)
    }
  }

  function keydown(e: KeyboardEvent) {
    if (e.defaultPrevented || e.isComposing || e.ctrlKey || e.metaKey || document.querySelector("dialog[open]")) return
    if (e.target !== document.body && !screen.contains(e.target as Node)) return
    if (e.target instanceof HTMLSelectElement) return
    const plain = !e.altKey && !(e.target instanceof HTMLButtonElement || e.target instanceof HTMLInputElement)
    if (audio && (e.altKey && e.code === "KeyP" || plain && e.key === " " && screen.dataset.phase !== "receive")) {
      e.preventDefault()
      if (!e.repeat) audio.toggle.click()
    } else if (plain && e.key === "Enter" && screen.dataset.phase !== "receive") {
      e.preventDefault()
      if (!e.repeat) get(".primary")?.click()
    }
  }

  function focusChanged(e: FocusEvent) {
    if (!(e.target instanceof HTMLElement && e.target.closest("dialog[open]"))) return
    audio?.pause()
    if (screen.dataset.phase === "send" && !key) render()
  }

  request("start")
  window.addEventListener("keydown", keydown)
  document.addEventListener("focusin", focusChanged)
  return () => {
    window.removeEventListener("keydown", keydown)
    document.removeEventListener("focusin", focusChanged)
    reset()
    screen.remove()
  }
}
