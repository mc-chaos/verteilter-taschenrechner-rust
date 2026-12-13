import { expect, test } from "@playwright/test";
import { submitCalculation } from "./support";

// docs/testing.md (End-to-End): Genau zehn neueste Historieneinträge mit
// Zeitstempeln; mehr als zehn Berechnungen.
// docs/SPECS.md §3/§8: höchstens zehn Einträge, neueste zuerst, jeder mit
// Zeitpunkt, Rechnung und Ergebnis.

test.describe("Verlauf", () => {
  test("zeigt nach mehr als zehn Berechnungen genau die zehn neuesten mit Zeitstempel", async ({
    page,
    request,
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

    const history = await (await request.get("/api/history")).json();
    expect(history.items).toHaveLength(10);
  });
});
