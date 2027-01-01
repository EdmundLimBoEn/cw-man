const HOP = 85
const RATE = 8000

class VailProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super()
    this.api = new WebAssembly.Instance(options.processorOptions.module).exports
    this.decoder = this.api.cw_vail_new()
    if (!this.decoder) throw Error("Vail initialization failed")
    this.ptr = this.api.cw_vail_input(this.decoder)
    this.used = this.phase = this.sum = this.frames = 0
    this.port.onmessage = ({data}) => {
      if (data === "finish" && this.decoder) {
        if (this.used) {
          this.input.fill(0, this.used)
          this.api.cw_vail_feed(this.decoder)
        }
        this.api.cw_vail_finish(this.decoder)
        this.report(true)
        this.api.cw_vail_free(this.decoder)
        this.decoder = 0
      }
    }
  }

  report(done) {
    const api = this.api, d = this.decoder
    const ptr = api.cw_vail_text(d)
    const bytes = new Uint8Array(api.memory.buffer, ptr)
    let text = ""
    for (let i = 0; bytes[i]; i++) text += String.fromCharCode(bytes[i])
    this.port.postMessage({text, wpm: api.cw_vail_wpm(d), pitch: api.cw_vail_pitch(d), done})
  }

  process(inputs) {
    if (!this.decoder) return false
    const mono = inputs[0][0]
    if (!mono) return true
    // Integrate the filtered signal over each 8 kHz period. Carry fractional
    // samples across render quanta, including at 44.1 kHz.
    for (let i = 0; i < mono.length; i++) {
      const x = mono[i]
      const take = Math.min(RATE, sampleRate - this.phase)
      this.sum += x * take
      this.phase += take
      if (this.phase < sampleRate) continue
      // A feed can grow WASM memory and detach the previous view.
      if (!this.used) this.input = new Int16Array(this.api.memory.buffer, this.ptr, HOP)
      this.input[this.used++] = Math.max(-32768, Math.min(32767, Math.round(this.sum * 32768 / sampleRate)))
      this.phase = RATE - take
      this.sum = x * this.phase
      if (this.used === HOP) {
        this.api.cw_vail_feed(this.decoder)
        this.used = 0
        if (++this.frames % 10 === 0) this.report(false)
      }
    }
    return true
  }
}
registerProcessor("cw-man-vail", VailProcessor)
