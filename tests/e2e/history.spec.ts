import { expect, test } from "@playwright/test";
import { loginAs } from "./auth-support";
import { submitCalculation } from "./support";

// docs/testing.md (End-to-End): Genau zehn neueste Historieneinträge mit
// Zeitstempeln; mehr als zehn Berechnungen.
// docs/SPECS.md §3/§8: höchstens zehn Einträge, neueste zuerst, jeder mit
// Zeitpunkt, Rechnung und Ergebnis.
// Die Retention von zehn Einträgen gilt nur für die Rolle `user`
// (docs/SPECS.md §3/§15); die Prüfung läuft deshalb als user1, nicht als
// admin, dessen Einträge ungetrimmt bleiben.

test.beforeEach(async ({ page }) => {
  await loginAs(page, "user1");
});

test.describe("Verlauf", () => {
  test("zeigt nach mehr als zehn Berechnungen genau die zehn neuesten mit Zeitstempel", async ({
    page,
  }) => {
    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");

    for (let i = 1; i <= 12; i += 1) {
      await submitCalculation(page, String(i), "+", String(i));
    }
    await expect(page.locator("#current-result")).toHaveText("24");

    const rows = page.locator("#records-body li");
    await expect(rows).toHaveCount(10);

    // Neueste zuerst: die letzte Berechnung ist Zeile 1.
    await expect(rows.first()).toContainText("12 + 12");
    await expect(rows.first()).toContainText("= 24");
    await expect(rows.nth(1)).toContainText("11 + 11");
    await expect(rows.nth(9)).toContainText("3 + 3");

    for (let index = 0; index < 10; index += 1) {
      const time = rows.nth(index).locator("time");
      await expect(time).toHaveAttribute("datetime", /^\d{4}-\d{2}-\d{2}T/);
      await expect(time).not.toHaveText("Zeitpunkt unbekannt");
    }

    // page.request teilt die Cookies des Browser-Kontexts; der request-Fixture
    // täte das nicht und bekäme ohne Session nur 401.
    const history = await (await page.request.get("/api/history")).json();
    expect(history.items).toHaveLength(10);
  });
});
