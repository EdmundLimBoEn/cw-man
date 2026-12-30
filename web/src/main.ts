import { ask, init, type Settings } from "./engine";
import type { Context } from "./context";
import { play, stop, sidetone } from "./audio";
import { connect } from "./input";
import { mount as trainer } from "./trainer";
import { mount as qso } from "./qso";
import { mount as mountListener } from "./listener";
declare const CW_VAIL: boolean;
import { load } from "./store";

const el = (id: string) => document.getElementById(id)!;
const dialog = el("preferences") as HTMLDialogElement;
const form = dialog.querySelector("form")!;
const controls = Array.from(
  form.querySelectorAll<HTMLInputElement | HTMLSelectElement>("input,select"),
);
const root = el("screen");
function warning(message: string) {
  el("warning").textContent = message;
  el("warning").hidden = false;
}

async function start() {
  const [, store] = await Promise.all([
    init(),
    load(() =>
      warning(
        "Progress can’t be saved in this browser. Export it before leaving.",
      ),
    ),
  ]);
  let destroy = () => {};
  let closeListener: (() => void) | undefined;
  let page: "trainer" | "qso" = location.hash === "#qso" ? "qso" : "trainer";
  const ctx: Context = {
    ...store.data,
    save() {
      store.save(ctx);
    },
    navigate,
  };
  function navigate(next: "trainer" | "qso" | "settings") {
    if (next === "settings") {
      (form.elements.namedItem("effective") as HTMLInputElement).max = "45";
      for (const input of controls) {
        const value = ctx.settings[input.name as keyof Settings];
        if (input instanceof HTMLInputElement && input.type === "checkbox")
          input.checked = Boolean(value);
        else input.value = String(value);
      }
      updateRanges();
      el("invalid").textContent = "";
      if (CW_VAIL) closeListener = mountListener(el("listener"));
      dialog.showModal();
      dialog.scrollTop = 0;
      return;
    }
    destroy();
    stop();
    sidetone(false, ctx.settings.pitch);
    root.replaceChildren();
    root.className = "";
    page = next;
    history.replaceState(null, "", "#" + page);
    el("station").textContent = ctx.settings.call;
    for (const id of ["trainer", "qso"])
      el(id).setAttribute("aria-current", String(page === id));
    destroy = (page === "trainer" ? trainer : qso)(root, ctx);
    window.scrollTo(0, 0);
  }
  function settings() {
    const result = { ...ctx.settings };
    for (const input of controls) {
      const key = input.name as keyof Settings;
      const value =
        input instanceof HTMLInputElement && input.type === "checkbox"
          ? input.checked
          : typeof result[key] === "number"
            ? Number(input.value)
            : key === "call" || key === "name"
              ? input.value.trim().toUpperCase()
              : input.value;
      Object.assign(result, { [key]: value });
    }
    return result;
  }
  function updateRanges() {
    const speed = form.elements.namedItem("wpm") as HTMLInputElement;
    const effective = form.elements.namedItem("effective") as HTMLInputElement;
    effective.max = speed.value;
    for (const input of controls) {
      if (input.dataset.unit)
        input.previousElementSibling!.textContent =
          input.value + " " + input.dataset.unit;
    }
  }
  form.oninput = updateRanges;
  form.onsubmit = (event) => {
    event.preventDefault();
    const next = settings();
    if (!ask<boolean>({ op: "valid", call: next.call })) {
      el("invalid").textContent = "Choose a supported callsign, such as K0EDL.";
      form.querySelector<HTMLInputElement>('[name="call"]')!.focus();
      return;
    }
    if (ctx.settings.koch !== next.koch) ctx.level = 0;
    ctx.settings = next;
    ctx.save();
    dialog.close();
    navigate(page);
  };
  el("listen").onclick = () =>
    play("CQ DE " + settings().call, settings(), 23, () => {});
  el("cancel").onclick = () => dialog.close();
  dialog.onclose = () => {
    stop();
    closeListener?.();
    el("listener").replaceChildren();
  };
  for (const button of form.querySelectorAll<HTMLButtonElement>(
    "[data-device]",
  )) {
    button.onclick = async () => {
      try {
        el("deviceStatus").textContent = await connect(
          button.dataset.device as "midi" | "serial" | "hid",
        );
      } catch {
        el("deviceStatus").textContent =
          "Couldn’t connect. Check device permissions and browser support.";
      }
    };
  }
  el("export").onclick = () => {
    const { progress, settings, level } = ctx;
    const a = document.createElement("a");
    a.href = URL.createObjectURL(
      new Blob([JSON.stringify({ progress, settings, level }, null, 2)], {
        type: "application/json",
      }),
    );
    a.download = "cw-man-progress.json";
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  };
  el("trainer").onclick = () => navigate("trainer");
  el("qso").onclick = () => navigate("qso");
  el("settings").onclick = () => navigate("settings");
  window.addEventListener("hashchange", () =>
    navigate(location.hash === "#qso" ? "qso" : "trainer"),
  );
  for (const type of ["keydown", "keyup", "keypress"]) {
    window.addEventListener(
      type,
      (event) => {
        if (!dialog.open) return;
        event.stopImmediatePropagation();
      },
      true,
    );
  }
  navigate(page);
  if ("serviceWorker" in navigator) {
    navigator.serviceWorker
      .register("/sw.js")
      .catch(() => warning("Offline practice is unavailable in this browser."));
  }
}
start().catch((error) => {
  console.error(error);
  warning("CW MAN couldn’t start. Reconnect and reload this page.");
});
