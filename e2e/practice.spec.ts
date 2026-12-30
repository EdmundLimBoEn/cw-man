import { test, expect, type Page } from "@playwright/test";
import { mkdir } from "node:fs/promises";

async function capture(page: Page, name: string) {
  await expect(page.locator("#warning")).toBeHidden();
  const size = await page.evaluate(() => ({
    content: document.documentElement.scrollWidth,
    viewport: innerWidth,
    excessHeight: document.documentElement.scrollHeight - innerHeight,
  }));
  expect(size.content).toBeLessThanOrEqual(size.viewport);
  expect(size.excessHeight, name).toBeLessThanOrEqual(1);
  if (process.env.CW_REVIEW) {
    await mkdir("docs/review", { recursive: true });
    await page.screenshot({
      path: "docs/review/" + name + ".png",
      animations: "disabled",
    });
  }
}

for (const [device, width, height] of [
  ["desktop", 1440, 900],
  ["ios", 393, 852],
] as const) {
  test.describe(device, () => {
    test.use({
      viewport: { width, height },
      deviceScaleFactor: 2,
      hasTouch: device === "ios",
    });
    test("trainer and POTA copy, correction and sending", async ({ page }) => {
      const errors: string[] = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto("/");
      const screen = page.locator("#screen");
      await expect(screen).toContainText("E");
      await expect(screen).toContainText("T");
      await capture(
        page,
        device === "ios" ? "ios-practice" : "desktop-trainer",
      );
      await page.locator("#qso").click();
      await expect(screen).toContainText(/Receiving/i);
      await expect(screen).not.toContainText("IN AU-0123 NAME PETE");
      await capture(page, device + "-qso-receiving");
      const copy = screen.locator("textarea");
      await copy.focus();
      await page.keyboard.type(
        "K0EDL DE VK3AIT/P UR 597 579 IN AU-0123 NAME PETE BK",
      );
      await page.keyboard.press("Enter");
      await expect(screen).toContainText(/Copy checked/i);
      await expect(screen.locator("del").first()).toBeVisible();
      await expect(screen.locator("ins").first()).toBeVisible();
      await capture(page, device + "-qso-checked");
      await screen.getByRole("button", { name: /Send your reply/i }).click();
      await expect(screen).toContainText(/NAME EDMUND BK/);
      await capture(page, device + "-qso-sending");
      await page.keyboard.down("Space");
      await page.waitForTimeout(60);
      await page.keyboard.up("Space");
      await expect(screen).not.toContainText(/Receiving/i);
      expect(errors).toEqual([]);
    });
  });
}

test("locked digits, three hints, incorrect and correct answers, then a fresh challenge", async ({
  page,
}) => {
  await page.goto("/");
  const key = (letter: string) => page.locator('[data-key="' + letter + '"]');
  await expect(key("0")).toBeDisabled();
  await page.keyboard.press("0");
  await expect(page.locator(".tr-feedback")).toHaveText("What did you hear?");
  for (const correct of [false, true]) {
    for (let i = 0; i < 3; i++)
      await page.locator('[data-action="hint"]').click();
    const target = (await page.locator(".tr-feedback").innerText()).trim()[0];
    expect(["E", "T"]).toContain(target);
    const letter = correct ? target : target === "E" ? "T" : "E";
    if (correct) await page.keyboard.press(letter);
    else await key(letter).click();
    await expect(key(target)).toHaveClass(/correct/);
    if (!correct) await expect(key(letter)).toHaveClass(/chosen/);
    await page.locator('[data-action="next"]').click();
  }
  await page.reload();
  await page.locator('[data-action="stats"]').click();
  await expect(page.getByRole("dialog")).toContainText("1 / 2");
  await page.locator('[data-action="close"]').click();
  await page.locator('[data-action="levels"]').click();
  const index = await page
    .locator("dialog option")
    .filter({ hasText: "Challenge" })
    .first()
    .getAttribute("value");
  await page.locator("#screen dialog select").selectOption(index!);
  await page.locator('[data-action="start"]').click();
  await expect(page.locator('[data-action="hint"]')).toHaveCount(0);
  await expect(page.locator(".tr-title")).toContainText("0 / 3");
});

test("a single paddle tap yields a timed dit in Playground", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.locator("#station")).toHaveText("K0EDL");
  await page.locator("#settings").click();
  await page.locator('[name="mode"]').selectOption("A");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await page.locator('[data-action="playground"]').click();
  await page.keyboard.press("ArrowLeft");
  await expect(page.locator(".tr-decoded")).toContainText("Yours E");
  await expect(page.locator(".tr-decoded")).toContainText("20.0 WPM");
  await page.locator('[data-action="clear"]').click();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator(".tr-decoded")).toContainText("Yours T");
});

test("wrong keying requests a repeat, then a fully keyed POTA reply completes the contact", async ({
  page,
}) => {
  await page.goto("/#qso");
  await page
    .getByLabel("Your copy")
    .fill("K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK");
  await page.keyboard.press("Enter");
  await expect(page.locator(".q-summary")).toContainText("100%");
  await page.getByRole("button", { name: "Send your reply" }).click();
  const time = new Date("2026-03-01T12:00:00Z");
  await page.clock.install({ time });
  await page.clock.pauseAt(new Date(+time + 60000));
  await page.evaluate(() => {
    Object.defineProperty(AudioContext.prototype, "currentTime", {
      get: () => performance.now() / 1000,
    });
  });
  async function key(pattern: string) {
    const events = pattern.split("");
    for (const symbol of events) {
      if (symbol === " " || symbol === "/") {
        await page.clock.runFor(symbol === " " ? 120 : 360);
      } else {
        await page.keyboard.down("Space");
        await page.clock.runFor(symbol === "." ? 60 : 180);
        await page.keyboard.up("Space");
        await page.clock.runFor(60);
      }
    }
    await page.clock.runFor(150);
    await page.locator(".q-work .primary").click();
  }
  await key(".");
  await expect(page.locator(".q-live")).toContainText("AGN?");
  await key(
    ".-./- ..-/..- .-./..... ..... ----./..... ..... ----./-. .- -- ./." +
      " -.. -- ..- -. -../-... -.-",
  );
  await expect(page.locator(".q-title")).toContainText("Contact complete");
  await expect(page.locator(".q-script")).toHaveText("TU 73 E E");
});

test("on-air practice uses the audio worker, checks typed copy and requires keying", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...args) {
      const data = this.buffer!.getChannelData(0);
      document.documentElement.dataset.air = String(
        data.some((x) => Math.abs(x) > 0.05),
      );
      start.apply(this, args);
    };
  });
  await page.goto("/#qso");
  await page.getByLabel("Band conditions").selectOption("air");
  await expect(page.getByText("Use example")).toHaveCount(0);
  await page.getByRole("button", { name: "Play", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("data-air", "true", {
    timeout: 15000,
  });
  await page.getByLabel("Your copy").fill("WRONG");
  await page.keyboard.press("Enter");
  await expect(page.locator(".q-summary")).toContainText("Review");
  await page.getByRole("button", { name: "Send your reply" }).click();
  await expect(page.getByText("Send automatically")).toBeHidden();
  await expect(page.locator(".q-work .primary")).toBeDisabled();
});
