import { test, expect } from "@playwright/test";

test("rejects an invalid identity and persists station preferences offline", async ({
  page,
  context,
}) => {
  await page.goto("/");
  await expect(page.locator("#station")).toHaveText("K0EDL");
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  const call = page.getByLabel("Callsign", { exact: true });
  await call.fill("QQQQ");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("supported callsign");
  await call.fill("vk3alt/p");
  await page.locator('[name="wpm"]').fill("10");
  await expect(page.locator('[name="effective"]')).toHaveValue("10");
  await page.locator('[name="mode"]').selectOption("B");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator("#station")).toHaveText("VK3ALT/P");
  await page.waitForFunction(() => !!navigator.serviceWorker.controller);
  await context.setOffline(true);
  await page.reload();
  await expect(page.locator("#station")).toHaveText("VK3ALT/P");
  await page.locator("#settings").click();
  await expect(page.locator('[name="mode"]')).toHaveValue("B");
  await expect(page.locator('[name="wpm"]')).toHaveValue("10");
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.locator("#export").click(),
  ]);
  const { readFile } = await import("node:fs/promises");
  const saved = JSON.parse(await readFile(await download.path(), "utf8"));
  expect(saved.settings).toMatchObject({
    call: "VK3ALT/P",
    effective: 10,
    mode: "B",
  });
  await expect(page.locator("#warning")).toBeHidden();
});

test("preview plays actual samples on the Web Audio clock", async ({
  page,
}) => {
  await page.addInitScript(() => {
    const original = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...args) {
      const data = this.buffer!.getChannelData(0);
      document.documentElement.dataset.samples = String(
        data.filter((x) => Math.abs(x) > 0.01).length,
      );
      original.apply(this, args);
    };
  });
  await page.goto("/");
  await expect(page.locator("#station")).toHaveText("K0EDL");
  await page.locator("#settings").click();
  await page.locator("#listen").click();
  await expect
    .poll(async () =>
      Number(await page.locator("html").getAttribute("data-samples")),
    )
    .toBeGreaterThan(10000);
});
