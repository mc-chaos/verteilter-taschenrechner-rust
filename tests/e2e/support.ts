import { expect } from "@playwright/test";
import type { Page } from "@playwright/test";

// Gemeinsamer Ablauf für eine vollständige Berechnungsinteraktion über die
// WebUI: Eingabe, Operatorauswahl, Absenden und Warten, bis der Rechenpfad
// geantwortet hat und die Oberfläche wieder bereit ist. Kein fest
// verdrahteter Port und keine direkte Backend-Adresse.
export async function submitCalculation(
  page: Page,
  operandA: string,
  operator: string,
  operandB: string,
): Promise<void> {
  await page.locator("#operand-a").fill(operandA);
  await page.locator("#operator").selectOption(operator);
  await page.locator("#operand-b").fill(operandB);

  const calculated = page.waitForResponse(
    (response) =>
      new URL(response.url()).pathname === "/api/calculate" &&
      response.request().method() === "POST",
  );

  await page.locator("#calculate-btn").click();
  await calculated;
  // Der Button wird erst wieder freigegeben, wenn die Interaktion inklusive
  // Verlaufs-Neuladen abgeschlossen ist; sonst würde der nächste Klick
  // verworfen.
  await expect(page.locator("#calculate-btn")).toBeEnabled();
  await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
}
