import "/validation.js";
import {
  exportBrowserLog,
  readInitialPageTraceContext,
  setCurrentTraceContext,
  startNewTrace,
  tracedFetch,
  withInteractionSpan,
} from "/otel-browser.js";

const { validateOperands } = globalThis.CalculatorValidation;

const ZERO_DIVISOR_MESSAGE = "Null ist als Divisor nicht erlaubt.";
const INVALID_HISTORY_MESSAGE = "Ungültige Antwort beim Laden der Berechnungen.";
const HISTORY_UNAVAILABLE_MESSAGE = "Berechnungen sind momentan nicht verfügbar.";
const HISTORY_ERROR_MESSAGE = "Die letzten Berechnungen konnten nicht geladen werden.";
const CALCULATION_ERROR_MESSAGE = "Die Berechnung konnte nicht ausgeführt werden.";
const INVALID_RESULT_MESSAGE = "Die Berechnung hat kein gültiges Ergebnis geliefert.";
const SERVICE_UNREACHABLE_MESSAGE = "Der Rechendienst ist momentan nicht erreichbar.";

const operatorSymbols = { "+": "+", "-": "−", "*": "×", "/": "÷" };

const calculatorForm = document.getElementById("calculator-form");
const operandA = document.getElementById("operand-a");
const operator = document.getElementById("operator");
const operandB = document.getElementById("operand-b");
const calculateButton = document.getElementById("calculate-btn");
const calculateLabel = document.getElementById("calculate-label");
const consoleStatus = document.getElementById("console-status");
const currentResult = document.getElementById("current-result");
const errorBanner = document.getElementById("error-banner");
const recordsBody = document.getElementById("records-body");
const recordsEmpty = document.getElementById("records-empty");

let isLoading = false;

function showError(message) {
  errorBanner.textContent = message;
  errorBanner.hidden = false;
}

function clearError() {
  errorBanner.textContent = "";
  errorBanner.hidden = true;
}

function markInvalid(input, invalid) {
  input.setAttribute("aria-invalid", String(invalid));
}

function isZeroDivision() {
  if (operator.value !== "/" || operandB.value.trim() === "") {
    return false;
  }
  const result = validateOperands("0", operandB.value, "/");
  return !result.ok && result.error === ZERO_DIVISOR_MESSAGE;
}

function updateZeroDivisionGuard() {
  const blocked = isZeroDivision();
  calculateButton.disabled = blocked || isLoading;
  markInvalid(operandB, blocked);

  if (blocked) {
    showError(ZERO_DIVISOR_MESSAGE);
  } else if (errorBanner.textContent === ZERO_DIVISOR_MESSAGE) {
    clearError();
  }
  return blocked;
}

function setLoading(loading) {
  isLoading = loading;
  calculateButton.setAttribute("aria-busy", String(loading));
  calculateLabel.textContent = loading ? "Berechnung läuft …" : "Berechnen";
  consoleStatus.textContent = loading ? "Berechnung läuft …" : "Bereit";
  updateZeroDivisionGuard();
}

function apiErrorMessage(payload, fallback) {
  if (payload && typeof payload.detail === "string") {
    return payload.detail;
  }
  return fallback;
}

async function readJson(response) {
  try {
    return await response.json();
  } catch {
    return null;
  }
}

function formatTimestamp(timestamp) {
  const date = new Date(timestamp);
  if (Number.isNaN(date.getTime())) {
    return "Zeitpunkt unbekannt";
  }
  return new Intl.DateTimeFormat("de-DE", {
    dateStyle: "short",
    timeStyle: "medium",
  }).format(date);
}

function renderRecord(item, index) {
  const row = document.createElement("li");
  row.className = "record-row";

  const recordIndex = document.createElement("span");
  recordIndex.className = "record-index";
  recordIndex.textContent = String(index + 1).padStart(2, "0");

  const timestamp = document.createElement("time");
  timestamp.className = "record-time";
  timestamp.dateTime = item.created_at;
  timestamp.textContent = formatTimestamp(item.created_at);

  const expression = document.createElement("span");
  expression.className = "record-expression";
  const symbol = operatorSymbols[item.operator] || item.operator;
  expression.textContent = `${item.operand_a} ${symbol} ${item.operand_b}`;

  const result = document.createElement("strong");
  result.className = "record-result";
  result.textContent = `= ${item.result}`;

  row.append(recordIndex, timestamp, expression, result);
  return row;
}

async function loadRecentRecords(parentContext = null) {
  recordsBody.setAttribute("aria-busy", "true");
  if (recordsBody.childElementCount === 0) {
    recordsEmpty.textContent = "Berechnungen werden geladen …";
    recordsEmpty.hidden = false;
  }

  try {
    const response = await tracedFetch(
      "/api/history",
      { method: "GET" },
      "records.load",
      parentContext,
    );
    const data = await readJson(response);

    if (!response.ok) {
      recordsEmpty.textContent = HISTORY_UNAVAILABLE_MESSAGE;
      recordsEmpty.hidden = false;
      showError(apiErrorMessage(data, HISTORY_ERROR_MESSAGE));
      return;
    }
    if (!data || !Array.isArray(data.items)) {
      showError(INVALID_HISTORY_MESSAGE);
      return;
    }

    const rows = data.items.slice(0, 10).map(renderRecord);
    recordsBody.replaceChildren(...rows);
    recordsEmpty.textContent = "Noch keine Berechnungen vorhanden.";
    recordsEmpty.hidden = rows.length > 0;
  } catch {
    recordsEmpty.textContent = HISTORY_UNAVAILABLE_MESSAGE;
    recordsEmpty.hidden = false;
    showError(HISTORY_ERROR_MESSAGE);
  } finally {
    recordsBody.setAttribute("aria-busy", "false");
  }
}

async function submitCalculation() {
  const validation = validateOperands(operandA.value, operandB.value, operator.value);
  if (!validation.ok) {
    markInvalid(operandA, false);
    markInvalid(operandB, false);
    if (validation.error === ZERO_DIVISOR_MESSAGE) {
      markInvalid(operandB, true);
      operandB.focus();
    } else {
      const first = validateOperands(operandA.value, "0", "+");
      if (!first.ok) {
        markInvalid(operandA, true);
        operandA.focus();
      } else {
        markInvalid(operandB, true);
        operandB.focus();
      }
    }
    showError(validation.error);
    return;
  }

  clearError();
  setLoading(true);
  startNewTrace();

  try {
    await withInteractionSpan("ui.calculate", async (calcContext) => {
      const response = await tracedFetch(
        "/api/calculate",
        {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            operand_a: validation.first,
            operator: operator.value,
            operand_b: validation.second,
          }),
        },
        "calculator.calculate",
        calcContext,
      );
      const data = await readJson(response);

      if (!response.ok) {
        const message = apiErrorMessage(data, CALCULATION_ERROR_MESSAGE);
        showError(message);
        void exportBrowserLog("WARN", 13, message, {
          traceId: calcContext.traceId,
          spanId: calcContext.parentSpanId,
        });
        return;
      }
      if (!data || data.result === undefined || data.result === null) {
        showError(INVALID_RESULT_MESSAGE);
        void exportBrowserLog("WARN", 13, INVALID_RESULT_MESSAGE, {
          traceId: calcContext.traceId,
          spanId: calcContext.parentSpanId,
        });
        return;
      }

      currentResult.textContent = String(data.result);
      await loadRecentRecords(calcContext);
    });
  } catch {
    showError(SERVICE_UNREACHABLE_MESSAGE);
    void exportBrowserLog("WARN", 13, SERVICE_UNREACHABLE_MESSAGE);
  } finally {
    setLoading(false);
  }
}

calculatorForm.addEventListener("submit", (event) => {
  event.preventDefault();
  if (isLoading) {
    return;
  }
  if (updateZeroDivisionGuard()) {
    operandB.focus();
    return;
  }
  void submitCalculation();
});

operandA.addEventListener("input", () => markInvalid(operandA, false));
operandB.addEventListener("input", updateZeroDivisionGuard);
operator.addEventListener("change", updateZeroDivisionGuard);

document.addEventListener("DOMContentLoaded", () => {
  setCurrentTraceContext(readInitialPageTraceContext());
  updateZeroDivisionGuard();
  void loadRecentRecords();
});
