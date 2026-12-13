import { expect, test } from "@playwright/test";
import { submitCalculation } from "./support";

// docs/testing.md (End-to-End): `+`, `-`, `*`, `/`, Dezimalgenauigkeit sowie
// mehr als zehn Berechnungen.
// docs/SPECS.md §2: dezimale Genauigkeit, Quantisierung auf zehn
// Nachkommastellen, Festkomma ohne überflüssige Endnullen.
// docs/SPECS.md §8: Division durch Null wird clientseitig gesperrt.

test.describe("Berechnungen über die WebUI", () => {
  test("alle vier Operatoren liefern das exakte Ergebnis", async ({ page }) => {
    await page.goto("/");

    const cases: Array<[string, string, string, string]> = [
      ["7", "+", "5", "12"],
      ["7", "-", "5", "2"],
      ["7", "*", "5", "35"],
      ["7", "/", "5", "1.4"],
    ];
    for (const [a, operator, b, expected] of cases) {
      await submitCalculation(page, a, operator, b);
      await expect(page.locator("#current-result")).toHaveText(expected);
    }
  });

  test("rechnet dezimalgenau ohne Gleitkomma-Artefakte", async ({ page }) => {
    await page.goto("/");

    await submitCalculation(page, "0.1", "+", "0.2");
    await expect(page.locator("#current-result")).toHaveText("0.3");

    await submitCalculation(page, "1.1", "*", "1.1");
    await expect(page.locator("#current-result")).toHaveText("1.21");

    // Komma wird vor dem Senden zu Punkt normalisiert (SPECS §2/§8).
    await submitCalculation(page, "1,5", "-", "0,5");
    await expect(page.locator("#current-result")).toHaveText("1");
  });

  test("Division durch Null wird gesperrt und erzeugt keinen Eintrag", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");

    const entriesBefore = await page.locator("#records-body li").count();
    const firstBefore = entriesBefore > 0 ? await page.locator("#records-body li").first().innerText() : "";

    let calculateRequests = 0;
    page.on("request", (request) => {
      if (new URL(request.url()).pathname === "/api/calculate") {
        calculateRequests += 1;
      }
    });

    await page.locator("#operand-a").fill("1");
    await page.locator("#operator").selectOption("/");
    await page.locator("#operand-b").fill("0");

    await expect(page.locator("#calculate-btn")).toBeDisabled();
    await expect(page.locator("#operand-b")).toHaveAttribute("aria-invalid", "true");
    await expect(page.locator("#error-banner")).toHaveText("Null ist als Divisor nicht erlaubt.");

    await page.waitForTimeout(500);
    expect(calculateRequests).toBe(0);
    expect(await page.locator("#records-body li").count()).toBe(entriesBefore);
    if (entriesBefore > 0) {
      expect(await page.locator("#records-body li").first().innerText()).toBe(firstBefore);
    }
  });
});
