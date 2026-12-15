import { expect, test } from "@playwright/test";
import { loginAs } from "./auth-support";
import {
  OPERATORS,
  expectedResult,
  randomOperandPair,
  submitCalculation,
} from "./support";

// docs/testing.md (End-to-End): `+`, `-`, `*`, `/`, Dezimalgenauigkeit sowie
// mehr als zehn Berechnungen.
// docs/SPECS.md §2: dezimale Genauigkeit, Quantisierung auf zehn
// Nachkommastellen, Festkomma ohne überflüssige Endnullen.
// docs/SPECS.md §8: Division durch Null wird clientseitig gesperrt.
// Seit M11 ist der Login Pflicht; jede Prüfung startet als regulärer Nutzer
// (user1) in einer gültigen Session oder skippt sichtbar ohne Zugangsdaten.

test.beforeEach(async ({ page }) => {
  await loginAs(page, "user1");
});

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

// AC1 der M10-Abnahme: vier Durchläufe, je einer der vier Grundrechner, mit
// zufälligen ganzzahligen Operanden im gültigen Wertebereich (docs/SPECS.md
// §2). Das erwartete Ergebnis wird unabhängig von der WebUI exakt dezimal
// berechnet und auf zehn Nachkommastellen mit ROUND_HALF_UP quantisiert; es
// ist damit keine Kopie der Implementierung, sondern der fachliche Vertrag.
test.describe("Randomisierte Durchläufe je Operator", () => {
  for (const operator of OPERATORS) {
    test(`Durchlauf ${operator} mit zufälligen Operanden`, async ({ page }) => {
      await page.goto("/");

      const [operandA, operandB] = randomOperandPair(operator);
      await submitCalculation(page, String(operandA), operator, String(operandB));

      await expect(page.locator("#current-result")).toHaveText(
        expectedResult(operandA, operator, operandB),
      );
    });
  }
});
