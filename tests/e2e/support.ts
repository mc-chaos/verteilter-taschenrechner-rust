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

// docs/SPECS.md §2: Operanden sind endliche Dezimalzahlen im inklusiven
// Bereich [-1e12, 1e12] mit höchstens zehn Nachkommastellen; Ergebnisse
// werden auf zehn Nachkommastellen mit ROUND_HALF_UP quantisiert und als
// Festkomma ohne überflüssige Endnullen dargestellt.
export const OPERATORS = ["+", "-", "*", "/"] as const;
export type Operator = (typeof OPERATORS)[number];

const RESULT_SCALE = 10;
const OPERAND_MIN = -1000;
const OPERAND_MAX = 1000;

// Ganzzahliger Zufallsoperand im gültigen Wertebereich. Der engere Bereich
// hält Fehlerausgaben lesbar und deckt die Dezimalquantisierung der Division
// dennoch ab.
export function randomOperand(): number {
  return Math.floor(Math.random() * (OPERAND_MAX - OPERAND_MIN + 1)) + OPERAND_MIN;
}

// Operandenpaar je Operator. Bei Division ist der Divisor nie Null, weil die
// WebUI Division durch Null sperrt (docs/SPECS.md §8).
export function randomOperandPair(operator: Operator): [number, number] {
  const operandA = randomOperand();
  let operandB = randomOperand();
  if (operator === "/" && operandB === 0) {
    operandB = 1;
  }
  return [operandA, operandB];
}

// Erwartetes Ergebnis exakt dezimal berechnet, unabhängig von der WebUI und
// ohne binäre Gleitkomma-Arithmetik. Ganzzahlige Operanden machen `+`, `-`
// und `*` exakt; die Division wird auf zehn Nachkommastellen mit
// ROUND_HALF_UP quantisiert.
export function expectedResult(
  operandA: number,
  operator: Operator,
  operandB: number,
): string {
  if (!Number.isInteger(operandA) || !Number.isInteger(operandB)) {
    throw new Error("expectedResult erwartet ganzzahlige Operanden.");
  }
  const a = BigInt(operandA);
  const b = BigInt(operandB);
  switch (operator) {
    case "+":
      return (a + b).toString();
    case "-":
      return (a - b).toString();
    case "*":
      return (a * b).toString();
    case "/":
      return formatFixed(divideRoundHalfUp(a, b, RESULT_SCALE), RESULT_SCALE);
  }
  throw new Error(`Unbekannter Operator: ${String(operator)}`);
}

function divideRoundHalfUp(dividend: bigint, divisor: bigint, scale: number): bigint {
  if (divisor === 0n) {
    throw new Error("Division durch Null ist kein gültiger E2E-Fall.");
  }
  const factor = 10n ** BigInt(scale);
  const numerator = dividend * factor;
  const negative = (numerator < 0n) !== (divisor < 0n);
  const absoluteNumerator = numerator < 0n ? -numerator : numerator;
  const absoluteDivisor = divisor < 0n ? -divisor : divisor;

  let quotient = absoluteNumerator / absoluteDivisor;
  const remainder = absoluteNumerator % absoluteDivisor;
  // ROUND_HALF_UP: ab halbem Rest wird von der Null weg aufgerundet.
  if (remainder * 2n >= absoluteDivisor) {
    quotient += 1n;
  }
  return negative ? -quotient : quotient;
}

function formatFixed(scaledValue: bigint, scale: number): string {
  const negative = scaledValue < 0n;
  const digits = (negative ? -scaledValue : scaledValue).toString().padStart(scale + 1, "0");
  const integerPart = digits.slice(0, digits.length - scale);
  const fractionPart = digits.slice(digits.length - scale).replace(/0+$/, "");
  const magnitude = fractionPart === "" ? integerPart : `${integerPart}.${fractionPart}`;
  // Negative Null wird als "0" normalisiert (docs/SPECS.md §2).
  return negative && magnitude !== "0" ? `-${magnitude}` : magnitude;
}
