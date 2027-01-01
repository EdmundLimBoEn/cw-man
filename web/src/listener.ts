type Reading = {text:string; pitch:number; wpm:number; done:boolean}

export function mount(root:HTMLElement):()=>void {
  root.innerHTML = `
    <section class="cw-listener" aria-label="CW listener">
      <style>
        .cw-listener { display:grid; gap:.65rem; min-width:0; color:var(--ink) }
        .cw-listener > div { display:flex; align-items:center; flex-wrap:wrap; gap:.5rem }
        .cw-listener small { color:var(--muted); line-height:1.45 }
        .cw-listener span { margin-left:auto; color:var(--accent); font: .9rem var(--mono) }
        .cw-listener pre { margin:0; padding:.6rem 0; border-block:1px solid var(--line);
          white-space:pre-wrap; overflow-wrap:anywhere; max-height:8em; overflow:auto;
          font: 1rem/1.5 var(--mono); letter-spacing:.06em }
        .cw-listener button { min-height:44px }
        .cw-listener [hidden] { display:none }
      </style>
      <div><strong>CW listener</strong><span></span></div>
      <small>Decode a nearby keyer or a recording. Audio stays on this device and plays silently.</small>
      <div>
        <button type="button" class="quiet">Use microphone</button>
        <button type="button" class="quiet">Open audio file</button>
        <input type="file" hidden accept="audio/*">
        <button type="button" class="primary" hidden>Stop</button>
      </div>
      <small role="status"></small>
      <pre tabindex="0" aria-label="Decoded Morse" hidden></pre>
    </section>`
  const [mic, open, stop] = root.querySelectorAll("button")
  const file = root.querySelector("input")!
  const status = root.querySelector<HTMLElement>('[role="status"]')!
  const stats = root.querySelector("span")!
  const copy = root.querySelector("pre")!
  let dispose:(()=>void)|undefined

  function busy(active:boolean) {
    mic.hidden = open.hidden = active
    stop.hidden = !active
  }

  async function start(recording?:File) {
    if (dispose) return
    const controller = new AbortController()
    const {signal} = controller
    let ctx:AudioContext | undefined
    let node:AudioWorkletNode | undefined
    let stream:MediaStream | undefined
    let media:HTMLAudioElement | undefined
    let timeout:number | undefined
    let running = false
    let source:AudioNode | undefined

    function release() {
      source?.disconnect()
      source = undefined
      stream?.getTracks().forEach(track => track.stop())
      if (media) {
        media.pause()
        URL.revokeObjectURL(media.src)
        media.removeAttribute("src")
        media.load()
        media = undefined
      }
    }

    function close(message:string) {
      if (signal.aborted) return
      controller.abort()
      stop.onclick = null
      window.clearTimeout(timeout)
      release()
      node?.port.close()
      node?.disconnect()
      void ctx?.close()
      status.textContent = message
      busy(false)
      dispose = undefined
    }

    function finish() {
      if (signal.aborted || timeout !== undefined) return
      if (!node || !running) return close("Stopped.")
      release()
      node.port.postMessage("finish")
      timeout = window.setTimeout(() => close("Stopped before the last letters were decoded."), 2000)
    }

    dispose = () => close("")
    stop.onclick = finish
    busy(true)
    stats.textContent = copy.textContent = ""
    copy.hidden = true
    status.textContent = "Starting listener…"
    let failure = "Use HTTPS or localhost in a browser with AudioWorklet support."
    try {
      ctx = new AudioContext()
      if (!ctx.audioWorklet) return close(failure)
      await ctx.resume()
      if (signal.aborted) return
      failure = "The optional Vail decoder could not load. Check that it’s included in this build."
      const response = await fetch("./vail/vail.wasm", {signal})
      if (!response.ok) return close(failure)
      const [module] = await Promise.all([
        WebAssembly.compile(await response.arrayBuffer()),
        ctx.audioWorklet.addModule("./vail/vail-worklet.js")
      ])
      if (signal.aborted) return
      node = new AudioWorkletNode(ctx, "cw-man-vail", {
        channelCount:1, channelCountMode:"explicit", processorOptions:{module}
      })
      node.onprocessorerror = () => close("Decoding stopped. Try starting the listener again.")
      node.port.onmessage = ({data}:{data:Reading}) => {
        if (signal.aborted) return
        if (data.pitch > 0) {
          stats.textContent = data.pitch + " Hz" + (data.wpm > 0 ? " · " + data.wpm + " WPM" : "")
          if (data.text !== copy.textContent) {
            copy.textContent = data.text
            copy.hidden = !data.text
            copy.scrollTop = copy.scrollHeight
          }
        }
        if (data.done) close(copy.hidden ? "No Morse detected." : "Finished.")
      }

      // Suppress out-of-band audio before the worklet converts to 8 kHz.
      const filter = ctx.createBiquadFilter()
      filter.type = "lowpass"
      filter.frequency.value = 1600
      filter.Q.value = -3
      filter.connect(node).connect(ctx.destination)
      if (recording) {
        failure = "Couldn’t play this file. Try a WAV recording."
        media = new Audio()
        media.addEventListener("ended", finish, {signal})
        media.addEventListener("error", () => close(failure), {signal})
        source = ctx.createMediaElementSource(media)
        source.connect(filter)
        media.src = URL.createObjectURL(recording)
        running = true
        await media.play()
        if (!signal.aborted) status.textContent = "Decoding file in real time…"
      } else {
        failure = "Check microphone access and try again."
        status.textContent = "Waiting for microphone access…"
        stream = await navigator.mediaDevices.getUserMedia({audio:{
          channelCount:1, echoCancellation:false, autoGainControl:false, noiseSuppression:false
        }})
        if (signal.aborted) return release()
        stream.getAudioTracks()[0].addEventListener("ended", finish, {signal})
        source = ctx.createMediaStreamSource(stream)
        source.connect(filter)
        running = true
        status.textContent = "Listening for Morse…"
      }
    } catch {
      close(failure)
    }
  }

  mic.onclick = () => void start()
  open.onclick = () => file.click()
  file.onchange = () => {
    const audio = file.files?.[0]
    file.value = ""
    if (audio) void start(audio)
  }
  return () => {
    dispose?.()
    root.replaceChildren()
  }
}
