import { readFile } from "node:fs/promises";
import { expect, test, type Page } from "@playwright/test";

type ObservedPage = Page & { __runtimeErrors?: string[] };

test.beforeEach(async ({ page }) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(`console: ${message.text()}`);
  });
  page.on("pageerror", (error) => errors.push(`page: ${error.message}`));
  page.on("requestfailed", (request) => errors.push(`request: ${request.url()} ${request.failure()?.errorText ?? "failed"}`));
  page.on("response", (response) => {
    if (response.status() >= 400) errors.push(`response: ${response.status()} ${response.url()}`);
  });
  (page as ObservedPage).__runtimeErrors = errors;
  await page.goto("/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test.afterEach(async ({ page }) => {
  expect((page as ObservedPage).__runtimeErrors).toEqual([]);
});

test("builds, downloads, and restores a private capsule", async ({ page }, testInfo) => {
  await page.getByRole("button", { name: "Load sample" }).click();
  await expect(page.getByText("spans replaced")).toBeVisible();
  await expect(page.locator("#output")).not.toContainText("alex.morgan@example.com");

  const downloadEvent = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download capsule" }).click();
  const download = await downloadEvent;
  const downloadPath = await download.path();
  expect(downloadPath).not.toBeNull();
  const exported = await readFile(downloadPath!, "utf8");
  for (const rawValue of ["alex.morgan@example.com", "192.0.2.44", "416-555-0199", "SC12345678abcdefgh"]) {
    expect(exported).not.toContain(rawValue);
  }
  const stored = await page.evaluate(() => localStorage.getItem("support-capsule:last-safe"));
  expect(stored).not.toContain("alex.morgan@example.com");

  if (process.env.UPDATE_ASSETS === "1") {
    await page.screenshot({ path: `docs/assets/${testInfo.project.name}.png`, fullPage: true });
  }
  const receipt = await page.locator("#receipt").textContent();
  await page.reload();
  await expect(page.locator("#receipt")).toHaveText(receipt ?? "");
});

test("hostile input preserves the accepted capsule", async ({ page }) => {
  await page.getByRole("button", { name: "Load sample" }).click();
  const receipt = await page.locator("#receipt").textContent();
  await page.locator("#source").fill("{broken");
  await page.getByRole("button", { name: "Build safe capsule" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(page.locator("#receipt")).toHaveText(receipt ?? "");
});

test("uncertain detection blocks export", async ({ page }) => {
  await page.locator("#source").fill("service healthy and no identifiers were observed");
  await page.getByRole("button", { name: "Build safe capsule" }).click();
  const blocked = page.getByRole("button", { name: "Review required" });
  await expect(blocked).toBeDisabled();
  await expect(page.locator("#warning")).toContainText("review");
});

test("valid capsules with unknown raw fields are rejected", async ({ page }) => {
  await page.getByRole("button", { name: "Load sample" }).click();
  const original = await page.evaluate(() => localStorage.getItem("support-capsule:last-safe"));
  expect(original).not.toBeNull();
  await page.evaluate((stored) => {
    const capsule = JSON.parse(stored!) as Record<string, unknown>;
    capsule.raw_shadow = "alex.morgan@example.com";
    localStorage.setItem("support-capsule:last-safe", JSON.stringify(capsule));
  }, original);
  await page.reload();
  await expect(page.getByText("Your event braid appears here")).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("support-capsule:last-safe"))).toBeNull();

  await page.getByRole("button", { name: "Load sample" }).click();
  await page.evaluate(() => {
    const stored = localStorage.getItem("support-capsule:last-safe")!;
    const capsule = JSON.parse(stored) as { entities: Array<Record<string, unknown>> };
    const firstEntity = capsule.entities[0];
    if (!firstEntity) throw new Error("expected entity fixture");
    firstEntity.raw_shadow = "alex.morgan@example.com";
    localStorage.setItem("support-capsule:last-safe", JSON.stringify(capsule));
  });
  await page.reload();
  await expect(page.getByText("Your event braid appears here")).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("support-capsule:last-safe"))).toBeNull();
});

test("a valid capsule with mutated payload is rejected", async ({ page }) => {
  await page.getByRole("button", { name: "Load sample" }).click();
  await page.evaluate(() => {
    const stored = localStorage.getItem("support-capsule:last-safe")!;
    const capsule = JSON.parse(stored) as { sanitized_text: string };
    capsule.sanitized_text += " forged";
    localStorage.setItem("support-capsule:last-safe", JSON.stringify(capsule));
  });
  await page.reload();
  await expect(page.getByText("Your event braid appears here")).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("support-capsule:last-safe"))).toBeNull();
});

test("forced review button still cannot download", async ({ page }) => {
  await page.locator("#source").fill("service healthy and no identifiers were observed");
  await page.getByRole("button", { name: "Build safe capsule" }).click();
  let downloaded = false;
  page.on("download", () => { downloaded = true; });
  await page.locator("#download").evaluate((button: HTMLButtonElement) => { button.disabled = false; });
  await page.locator("#download").click();
  await page.waitForTimeout(150);
  expect(downloaded).toBe(false);
});

test("fresh salts prevent cross-capsule linking", async ({ page }) => {
  await page.getByRole("button", { name: "Load sample" }).click();
  const first = await page.evaluate(() => JSON.parse(localStorage.getItem("support-capsule:last-safe")!) as { receipt: string; entities: Array<{ kind: string; pseudonym: string; events: number[] }> });
  await page.getByRole("button", { name: "Load sample" }).click();
  const second = await page.evaluate(() => JSON.parse(localStorage.getItem("support-capsule:last-safe")!) as { receipt: string; entities: Array<{ kind: string; pseudonym: string; events: number[] }> });
  const firstEmail = first.entities.find((entity) => entity.kind === "email")!;
  const secondEmail = second.entities.find((entity) => entity.kind === "email")!;
  expect(firstEmail.events).toHaveLength(3);
  expect(secondEmail.events).toHaveLength(3);
  expect(firstEmail.pseudonym).not.toBe(secondEmail.pseudonym);
  expect(first.receipt).not.toBe(second.receipt);
});

test("keyboard, reduced motion, and responsive surface remain usable", async ({ page }) => {
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Skip to workbench" })).toBeFocused();
  await page.emulateMedia({ reducedMotion: "reduce" });
  await expect(page.locator(".hero-orbit")).toHaveCSS("animation-name", "none");
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBe(0);
});
