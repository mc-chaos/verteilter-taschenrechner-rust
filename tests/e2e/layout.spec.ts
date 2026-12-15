import { expect, test } from "@playwright/test";
import { loginAs } from "./auth-support";

// docs/testing.md (End-to-End): Horizontale Zweiteilung, Eingabe,
// Operatorauswahl und Ergebnis.
// docs/SPECS.md §8: Eingabe/Ergebnis oben, Verlauf unten; unter 820 px stapelt
// das Formular die Ergebnis-Konsole unter die Eingaben; unter 620 px werden
// die Tabellenüberschriften ausgeblendet.
// Seit M11 ist der Login Pflicht; die Session entsteht vor dem Setzen des
// Viewports, die Layout-Prüfungen laden die Seite danach neu.

test.beforeEach(async ({ page }) => {
  await loginAs(page, "user1");
});

test.describe("WebUI-Layout", () => {
  test("zeigt Eingabe und Ergebnis oben sowie den Verlauf unten", async ({ page }) => {
    await page.goto("/");

    await expect(page.locator("h1")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Neue Berechnung" })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Letzte 10 Berechnungen" })).toBeVisible();

    await expect(page.locator("#operand-a")).toBeVisible();
    await expect(page.locator("#operand-b")).toBeVisible();
    await expect(page.locator("#operator")).toBeVisible();
    await expect(page.locator("#calculate-btn")).toBeEnabled();

    await expect(page.locator("#current-result")).toHaveText("—");
    await expect(page.locator(".console-status")).toContainText("Bereit");

    const operators = await page
      .locator("#operator option")
      .evaluateAll((options) => options.map((option) => (option as HTMLOptionElement).value));
    expect(operators).toEqual(["+", "-", "*", "/"]);

    const top = await page.locator("#top-calculator-pane").boundingBox();
    const bottom = await page.locator("#bottom-records-pane").boundingBox();
    expect(top && bottom).toBeTruthy();
    expect(bottom!.y).toBeGreaterThan(top!.y);
  });

  test("teilt Formular und Konsole horizontal und stapelt unter 820 px", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/");

    const formWide = await page.locator("#calculator-form").boundingBox();
    const consoleWide = await page.locator(".result-console").boundingBox();
    expect(formWide && consoleWide).toBeTruthy();
    expect(consoleWide!.x).toBeGreaterThan(formWide!.x + formWide!.width - 5);

    await page.setViewportSize({ width: 800, height: 900 });
    const formNarrow = await page.locator("#calculator-form").boundingBox();
    const consoleNarrow = await page.locator(".result-console").boundingBox();
    expect(consoleNarrow!.y).toBeGreaterThan(formNarrow!.y + formNarrow!.height - 5);
  });

  test("blendet unter 620 px die Tabellenüberschriften aus", async ({ page }) => {
    await page.setViewportSize({ width: 600, height: 900 });
    await page.goto("/");
    await expect(page.locator(".ledger-labels")).toBeHidden();
    await expect(page.locator("#records-body")).toBeVisible();
  });
});
