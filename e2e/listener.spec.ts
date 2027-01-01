import { test, expect } from "@playwright/test";

if (process.env.CW_VAIL === "1") {
  test("the optional listener copies a clean Rust recording from a local file offline", async ({
    page,
    context,
  }) => {
    test.setTimeout(60000);
    await page.goto("/");
    await expect(page.locator("#station")).toHaveText("K0EDL");
    await page.waitForFunction(() => !!navigator.serviceWorker.controller);
    await context.setOffline(true);
    await page.reload();
    await page.locator("#settings").click();
    await page
      .locator("#listener input[type=file]")
      .setInputFiles("target/listening/clean.wav");
    const status = page.locator("#listener [role=status]");
    await expect(status).toHaveText("Finished.", { timeout: 40000 });
    await expect(page.locator("#listener pre")).toContainText(/CQ\s+DE/);
    await page.locator("#cancel").click();
    await expect(page.locator(".cw-listener")).toHaveCount(0);
  });
}
