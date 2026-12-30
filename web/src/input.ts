import { clock, sidetone, unlock } from "./audio";
import { ask, type Decoded, type Settings } from "./engine";

const DIT = 1,
  DAH = 2,
  KEY = 4;
const MAX_MARKS = 4096;
const bindings: Record<string, number> = {
  ArrowLeft: DIT,
  ControlLeft: DIT,
  Digit1: DIT,
  Digit9: DIT,
  Numpad1: DIT,
  Numpad9: DIT,
  ArrowRight: DAH,
  ControlRight: DAH,
  Digit3: DAH,
  Digit0: DAH,
  Numpad3: DAH,
  Numpad0: DAH,
};
type Contact = (source: string, mask: number) => void;
let hardware: Contact | undefined;

const straightIcon = `<svg aria-hidden="true" viewBox="0 0 24 24"><path d="M2 19h20M4 9l15 4M7 10v9m9-13h6m-3 0v7m0 4v2"/></svg>`;

export function mountKey(
  root: HTMLElement,
  settings: Settings,
  change: (d: Decoded) => void,
) {
  const { mode, pitch, wpm, tolerance } = settings;
  const straight = mode === "straight";
  const unit = 1.2 / wpm;
  const marks: [number, number][] = [];
  const sources = new Map<string, number>();
  const controls = document.createElement("div");
  controls.className = "cw-key";
  root.replaceChildren(controls);
  const events = new AbortController();
  const { signal } = events;
  let held = 0,
    memory = 0,
    squeezed = false;
  let last = "";
  let start: number | undefined;
  let boundary = 0,
    preview = 0,
    finish = 0;

  function decode(flush: boolean) {
    return ask<Decoded>({
      op: "decodeKey",
      wpm,
      tolerance,
      marks,
      now: clock() * 1000,
      flush,
    });
  }

  // Timers only wake the main thread. The audio clock defines both edges of
  // every paddle mark and the timestamps passed to the decoder.
  function at(time: number, task: () => void) {
    return window.setTimeout(task, Math.max(0, (time - clock()) * 1000));
  }

  function publish() {
    if (marks.length === MAX_MARKS) {
      interrupt();
      return;
    }
    const result = decode(false);
    const end = marks[marks.length - 1][1] / 1000;
    finish = at(end + 2.4 / result.wpm + 0.005, () => {
      finish = 0;
      change(decode(true));
    });
    change(result);
  }

  function next() {
    if (blocked()) {
      interrupt();
      return;
    }
    last = ask<string>({
      op: "paddle",
      mode,
      last,
      squeezed,
      released: !held,
      dit: !!(held & DIT),
      dah: !!(held & DAH),
      ditMemory: !!(memory & DIT),
      dahMemory: !!(memory & DAH),
    });
    memory = 0;
    squeezed = held === (DIT | DAH);
    if (!last) return;
    clearTimeout(finish);
    const prior = marks.at(-1);
    const down = Math.max(clock(), prior ? prior[1] / 1000 + unit : 0);
    const up = down + (last === "." ? unit : 3 * unit);
    sidetone(true, pitch, down);
    sidetone(false, pitch, up);
    marks.push([down * 1000, up * 1000]);
    preview = at(up, publish);
    boundary = at(up + unit - 0.005, next);
  }

  function blocked() {
    return (
      signal.aborted ||
      document.hidden ||
      !document.hasFocus() ||
      !!document.querySelector("dialog[open]")
    );
  }

  function contact(source: string, mask: number) {
    if (signal.aborted || (mask && (blocked() || marks.length >= MAX_MARKS)))
      return;
    if (mask) sources.set(source, mask);
    else sources.delete(source);
    const previous = held;
    held = 0;
    for (const value of sources.values()) held |= value;
    if (straight) held = held ? KEY : 0;
    else held &= DIT | DAH;
    if (previous === held) return;
    paint();

    if (held) unlock();
    if (straight) {
      if (held) {
        clearTimeout(finish);
        start = clock();
        sidetone(true, pitch);
      } else {
        release();
        publish();
      }
    } else if (last) {
      memory |= held & ~previous;
      if (held === (DIT | DAH)) squeezed = true;
    } else if (held) next();
  }

  function release() {
    if (start === undefined) return;
    sidetone(false, pitch);
    const down = Math.max(start * 1000, marks.at(-1)?.[1] ?? 0);
    marks.push([down, Math.max(clock() * 1000, down + 1)]);
    start = undefined;
  }

  function paint() {
    for (const button of controls.querySelectorAll("button")) {
      button.setAttribute(
        "aria-pressed",
        String(!!(held & Number(button.value))),
      );
      button.disabled = marks.length === MAX_MARKS;
    }
  }

  function interrupt() {
    reset();
    if (marks.length) change(decode(true));
  }

  function reset() {
    clearTimeout(boundary);
    clearTimeout(preview);
    clearTimeout(finish);
    finish = 0;
    if (start !== undefined) sidetone(false, pitch);
    start = undefined;
    held = memory = 0;
    squeezed = false;
    last = "";
    sources.clear();
    paint();
  }

  function pad(mask: number, label: string, icon: string) {
    const button = document.createElement("button");
    button.type = "button";
    button.value = String(mask);
    button.setAttribute("aria-pressed", "false");
    button.innerHTML = `${icon}<span>${label}</span>`;
    button.addEventListener(
      "pointerdown",
      (e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        button.setPointerCapture(e.pointerId);
        contact("pointer" + e.pointerId, mask);
      },
      { signal },
    );
    const up = (e: PointerEvent) => contact("pointer" + e.pointerId, 0);
    button.addEventListener("pointerup", up, { signal });
    button.addEventListener("pointercancel", up, { signal });
    button.addEventListener("lostpointercapture", up, { signal });
    button.addEventListener("contextmenu", (e) => e.preventDefault(), {
      signal,
    });
    button.addEventListener(
      "click",
      (e) => {
        // Assistive technologies can activate a button without a pointer or key.
        if (e.detail !== 0) return;
        const id = "click" + e.timeStamp;
        contact(id, mask);
        at(clock() + unit, () => contact(id, 0));
      },
      { signal },
    );
    controls.append(button);
  }

  if (straight) pad(KEY, "Straight key", straightIcon);
  else {
    pad(DIT, "Dit", '<i aria-hidden="true"></i>');
    pad(DAH, "Dah", '<i aria-hidden="true"></i>');
  }

  window.addEventListener(
    "keydown",
    (e) => {
      if (
        e.defaultPrevented ||
        e.isComposing ||
        e.altKey ||
        e.metaKey ||
        blocked()
      )
        return;
      if (e.ctrlKey && !e.code.startsWith("Control")) return;
      const target = e.target;
      if (
        target instanceof HTMLElement &&
        (target.isContentEditable || target.closest("input, textarea, select"))
      )
        return;
      const focused =
        target instanceof HTMLButtonElement && controls.contains(target);
      let mask = bindings[e.code];
      if (focused && (e.code === "Space" || e.code === "Enter"))
        mask = Number(target.value);
      else if (
        straight &&
        e.code === "Space" &&
        !(target instanceof HTMLButtonElement)
      )
        mask = KEY;
      if (!mask) return;
      e.preventDefault();
      if (!e.repeat) contact(e.code, mask);
    },
    { signal, capture: true },
  );
  window.addEventListener(
    "keyup",
    (e) => {
      if (!sources.has(e.code)) return;
      e.preventDefault();
      contact(e.code, 0);
    },
    { signal, capture: true },
  );
  function suspend() {
    if (held || last || finish) interrupt();
  }
  window.addEventListener("blur", suspend, { signal });
  document.addEventListener(
    "focusin",
    () => {
      if (blocked()) suspend();
    },
    { signal },
  );
  document.addEventListener("visibilitychange", suspend, { signal });
  hardware = contact;

  return {
    clear() {
      marks.length = 0;
      reset();
    },
    flush() {
      release();
      reset();
      return decode(true);
    },
    destroy() {
      events.abort();
      reset();
      if (hardware === contact) hardware = undefined;
      controls.remove();
    },
  };
}

type Device = "midi" | "hid" | "serial";
type Disconnect = () => void | Promise<void>;
const connected = new Map<Device, Disconnect>();
const pending = new Set<Device>();
const names = { midi: "MIDI", hid: "WebHID", serial: "Serial" };

export async function connect(type: Device): Promise<string> {
  const name = names[type];
  if (pending.has(type)) return `${name} is busy. Try again in a moment.`;
  pending.add(type);
  try {
    const close = connected.get(type);
    if (close) {
      await close();
      return `${name} disconnected.`;
    }
    unlock();
    if (type === "midi") await midi();
    else if (type === "hid") await hid();
    else await serial();
    return `${name} enabled. Select again to disconnect.`;
  } finally {
    pending.delete(type);
  }
}

async function midi() {
  const access = await navigator.requestMIDIAccess();
  const inputs = new Map<MIDIInput, Disconnect>();
  function sync() {
    for (const [input, close] of inputs) {
      if (input.state === "disconnected" || !access.inputs.has(input.id)) {
        close();
        inputs.delete(input);
      }
    }
    for (const input of access.inputs.values()) {
      if (input.state !== "connected" || inputs.has(input)) continue;
      const notes = new Map<number, string>();
      function release(channel?: number) {
        for (const [id, source] of notes) {
          if (channel === undefined || id >> 8 === channel) {
            hardware?.(source, 0);
            notes.delete(id);
          }
        }
      }
      input.onmidimessage = (event) => {
        if (event.data?.length !== 3) return;
        const [status, note, velocity] = event.data;
        const channel = status & 15,
          command = status >> 4;
        if (command === 11 && (note === 120 || note === 123)) release(channel);
        if (command !== 8 && command !== 9) return;
        const mask = [KEY, DIT, DAH][note >= 60 ? note - 60 : note];
        if (!mask) return;
        const id = (channel << 8) | note;
        const source = `midi:${input.id}:${id}`;
        const on = command === 9 && velocity > 0;
        if (on) notes.set(id, source);
        else notes.delete(id);
        hardware?.(source, on ? mask : 0);
      };
      inputs.set(input, () => {
        input.onmidimessage = null;
        release();
        void input.close().catch(() => {});
      });
    }
  }
  access.onstatechange = sync;
  sync();
  connected.set("midi", () => {
    access.onstatechange = null;
    for (const close of inputs.values()) close();
    connected.delete("midi");
  });
}

interface KeyHID extends EventTarget {
  open(): Promise<void>;
  close(): Promise<void>;
}
interface HIDAccess extends EventTarget {
  requestDevice(options: {
    filters: { usagePage: number }[];
  }): Promise<KeyHID[]>;
}

async function hid() {
  const api = (navigator as Navigator & { hid: HIDAccess }).hid;
  const [device] = await api.requestDevice({
    filters: [{ usagePage: 0xff00 }],
  });
  if (!device) throw new Error("No HID device selected.");
  await device.open();
  const events = new AbortController();
  const { signal } = events;
  device.addEventListener(
    "inputreport",
    (event) => {
      const { reportId, data } = event as Event & {
        reportId: number;
        data: DataView;
      };
      if (reportId !== 0 || data.byteLength !== 1) return;
      const mask = data.getUint8(0);
      if (mask <= 7) hardware?.("hid", mask);
    },
    { signal },
  );
  function detach() {
    events.abort();
    hardware?.("hid", 0);
    connected.delete("hid");
  }
  api.addEventListener(
    "disconnect",
    (event) => {
      if ((event as Event & { device: KeyHID }).device === device) detach();
    },
    { signal },
  );
  connected.set("hid", () => {
    detach();
    return device.close();
  });
}

interface KeyPort {
  open(options: { baudRate: number }): Promise<void>;
  readable: ReadableStream<Uint8Array> | null;
  close(): Promise<void>;
}

async function serial() {
  const api = (
    navigator as Navigator & { serial: { requestPort(): Promise<KeyPort> } }
  ).serial;
  const port = await api.requestPort();
  await port.open({ baudRate: 115200 });
  if (!port.readable) {
    await port.close();
    throw new Error("Serial port has no input.");
  }
  const reader = port.readable.getReader();
  // Parse a single ASCII digit per line across arbitrary USB chunk boundaries.
  // Never accumulate text from an unbounded or malformed stream.
  const pump = async () => {
    let mask = -1;
    let cr = false;
    try {
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        for (const byte of value) {
          if (byte === 10) {
            if (mask >= 0) hardware?.("serial", mask);
            mask = -1;
            cr = false;
          } else if (byte === 13 && !cr) cr = true;
          else
            mask =
              !cr && mask === -1 && byte >= 48 && byte <= 55 ? byte - 48 : -2;
        }
      }
    } finally {
      reader.releaseLock();
      hardware?.("serial", 0);
      connected.delete("serial");
      await port.close();
    }
  };
  // A physical unplug may reject both read and close.
  const finished = pump().catch(() => {});
  connected.set("serial", async () => {
    await reader.cancel().catch(() => {});
    await finished;
  });
}
