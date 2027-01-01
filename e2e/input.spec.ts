import { expect, test, type Page } from "@playwright/test";

async function playground(page: Page, mode = "straight") {
  await page.goto("/");
  await expect(page.locator("#station")).toHaveText("K0EDL");
  if (mode !== "straight") {
    await page.locator("#settings").click();
    await page.locator('[name="mode"]').selectOption(mode);
    await page.getByRole("button", { name: "Save", exact: true }).click();
  }
  await page.locator('[data-action="playground"]').click();
  const time = new Date("2026-03-01T12:00:00Z");
  await page.clock.install({ time });
  await page.clock.pauseAt(new Date(+time + 60000));
  // Let the real keyer, sidetone and WASM decoder share Playwright's clock.
  await page.evaluate(() => {
    Object.defineProperty(AudioContext.prototype, "currentTime", {
      get: () => performance.now() / 1000,
    });
  });
  return page.locator(".tr-decoded");
}

test("straight key merges overlapping contacts, ignores repeats and cancels on blur", async ({
  page,
}) => {
  const decoded = await playground(page);
  const key = page.getByRole("button", { name: "Straight key", exact: true });
  await page.keyboard.down("Space");
  await page.clock.runFor(20);
  await page.keyboard.down("Space");
  await page.keyboard.down("ControlLeft");
  await page.keyboard.up("Space");
  await expect(key).toHaveAttribute("aria-pressed", "true");
  await page.clock.runFor(40);
  await page.keyboard.up("ControlLeft");
  await page.clock.runFor(60);
  await page.keyboard.down("Space");
  await page.clock.runFor(180);
  await page.keyboard.up("Space");
  await expect(decoded).toContainText(/Yours\s*·−/);
  await page.clock.runFor(140);
  await expect(decoded).toContainText(/Yours\s*A\b/);
  await page.keyboard.down("Space");
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await expect(key).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.up("Space");
  await page.clock.runFor(300);
  await expect(decoded).toContainText(/Yours\s*A\b/);
});

for (const mode of ["A", "B"]) {
  test(`two independent touches release a mode ${mode} squeeze`, async ({
    page,
  }) => {
    const decoded = await playground(page, mode);
    const buttons = page.locator(".cw-key button");
    const [dit, dah] = await buttons.evaluateAll((nodes) =>
      nodes.map((node, id) => {
        const box = node.getBoundingClientRect();
        return { id, x: box.x + box.width / 2, y: box.y + box.height / 2 };
      }),
    );
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [dit],
    });
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchStart",
      touchPoints: [dit, dah],
    });
    await expect(page.locator('.cw-key [aria-pressed="true"]')).toHaveCount(2);
    await page.clock.runFor(40);
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchEnd",
      touchPoints: [],
    });
    await page.clock.runFor(600);
    await expect(decoded).toContainText(
      mode === "A" ? /Yours\s*E\b/ : /Yours\s*A\b/,
    );
    await expect(page.locator('.cw-key [aria-pressed="true"]')).toHaveCount(0);
  });
}

test("paddles repeat and remember an opposite tap between elements", async ({
  page,
}) => {
  const decoded = await playground(page, "A");
  await page.keyboard.down("Digit3");
  await page.clock.runFor(260);
  await page.keyboard.up("Digit3");
  await page.keyboard.press("ArrowLeft");
  await page.clock.runFor(600);
  await expect(decoded).toContainText(/Yours\s*G\b/);
  await page.keyboard.down("Digit9");
  await page.locator('[data-action="clear"]').click();
  await page.keyboard.up("Digit9");
  await page.clock.runFor(600);
  await expect(decoded).not.toContainText("WPM");
});

test("MIDI, HID and serial connections survive screen changes and release on disconnect", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const input = {
      id: "paddle",
      state: "connected",
      onmidimessage: null as null | ((event: { data: number[] }) => void),
      close: async () => {},
    };
    const midi = { inputs: new Map([[input.id, input]]) };
    const device = Object.assign(new EventTarget(), {
      open: async () => {},
      close: async () => {},
    });
    const hid = Object.assign(new EventTarget(), {
      requestDevice: async () => [device],
    });
    let stream: ReadableStreamDefaultController<Uint8Array>;
    const port = {
      open: async () => {},
      close: async () => {},
      readable: new ReadableStream({
        start(controller) {
          stream = controller;
        },
      }),
    };
    Object.defineProperties(navigator, {
      requestMIDIAccess: { value: async () => midi },
      hid: { value: hid },
      serial: { value: { requestPort: async () => port } },
    });
    window.addEventListener("fixture", (event) => {
      const data = (event as CustomEvent).detail;
      if (typeof data === "string")
        stream.enqueue(new TextEncoder().encode(data));
      else if (Array.isArray(data)) input.onmidimessage?.({ data });
      else if (data === null)
        hid.dispatchEvent(Object.assign(new Event("disconnect"), { device }));
      else
        device.dispatchEvent(
          Object.assign(new Event("inputreport"), {
            reportId: 0,
            data: new DataView(Uint8Array.of(data).buffer),
          }),
        );
    });
  });
  const decoded = await playground(page);
  await page.locator("#settings").click();
  for (const type of ["midi", "hid", "serial"]) {
    await page.locator(`[data-device="${type}"]`).click();
    await expect(page.locator("#deviceStatus")).toContainText("enabled");
  }
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await page.locator('[data-action="playground"]').click();
  const send = (detail: unknown) =>
    page.evaluate(
      (detail) => window.dispatchEvent(new CustomEvent("fixture", { detail })),
      detail,
    );
  await send([0x92, 0, 100]);
  await page.clock.runFor(60);
  await send([0x92, 0, 0]);
  await page.clock.runFor(60);
  await send(4);
  await page.clock.runFor(180);
  await send(null);
  await page.clock.runFor(60);
  await send("bad\n43\n4\r");
  await send("\n");
  await page.clock.runFor(60);
  await send("0\n");
  await page.clock.runFor(150);
  await expect(decoded).toContainText(/Yours\s*R\b/);
});
