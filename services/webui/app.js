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
// Jeder Fehlschlag des Einzelabrufs zeigt dieselbe Meldung: weder Existenz
// noch Status eines fremden Eintrags werden offengelegt.
const RESULT_NOT_FOUND_MESSAGE = "Der Eintrag wurde nicht gefunden.";
const RESULT_UNAVAILABLE_MESSAGE = "Der Eintrag konnte nicht geladen werden.";
const LOGIN_PATH = "/auth/login";
const USER_HISTORY_LIMIT = 10;
const ADMIN_HISTORY_LIMIT = 30;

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
const recordsTitle = document.getElementById("records-title");
const recordDetail = document.getElementById("record-detail");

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

function redirectToLogin() {
  // Die Session haelt der BFF im HttpOnly-Cookie; die WebUI speichert keine
  // Tokens. Nach dem Login leitet der BFF-Callback zurueck auf "/".
  window.location.assign(LOGIN_PATH);
}

function isUnauthorized(response) {
  return response.status === 401;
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

  const open = document.createElement("button");
  open.type = "button";
  open.className = "record-open";
  open.textContent = "Details";
  open.setAttribute("aria-label", `Details zu Berechnung ${index + 1} anzeigen`);
  open.addEventListener("click", () => {
    void openRecord(item.calculation_id, open);
  });

  row.append(recordIndex, timestamp, expression, result, open);
  return row;
}

function showRecordDetail(message) {
  recordDetail.textContent = message;
  recordDetail.hidden = false;
}

function formatRecordDetail(item) {
  const fields = [
    item.operand_a,
    item.operator,
    item.operand_b,
    item.result,
    item.created_at,
  ];
  if (fields.some((value) => value === undefined || value === null)) {
    return null;
  }
  const symbol = operatorSymbols[item.operator] || item.operator;
  return `${formatTimestamp(item.created_at)} · ${item.operand_a} ${symbol} ${item.operand_b} = ${item.result}`;
}

// Einzelabruf eines Eintrags. Jeder Fehlschlag zeigt dieselbe Meldung; ein
// 404 unterscheidet nicht zwischen fremd, nicht vorhanden oder Timeout.
async function openRecord(calculationId, trigger) {
  if (!calculationId) {
    showError(INVALID_HISTORY_MESSAGE);
    return;
  }

  recordDetail.hidden = true;
  trigger.setAttribute("aria-busy", "true");
  try {
    const response = await tracedFetch(
      `/api/results/${encodeURIComponent(calculationId)}`,
      { method: "GET", credentials: "same-origin" },
      "records.result",
    );
    if (isUnauthorized(response)) {
      redirectToLogin();
      return;
    }
    if (response.status === 404) {
      showRecordDetail(RESULT_NOT_FOUND_MESSAGE);
      return;
    }

    const data = await readJson(response);
    if (!response.ok) {
      showError(apiErrorMessage(data, RESULT_UNAVAILABLE_MESSAGE));
      return;
    }
    const detail = data ? formatRecordDetail(data) : null;
    if (!detail) {
      showError(INVALID_HISTORY_MESSAGE);
      return;
    }
    showRecordDetail(detail);
  } catch {
    showError(RESULT_UNAVAILABLE_MESSAGE);
  } finally {
    trigger.setAttribute("aria-busy", "false");
  }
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
      { method: "GET", credentials: "same-origin" },
      "records.load",
      parentContext,
    );
    if (isUnauthorized(response)) {
      redirectToLogin();
      return;
    }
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

    // Die API begrenzt selbst: 10 eigene Eintraege fuer `user`, bis zu 30
    // Zeilen (Union der neuesten 10 je Nutzer) fuer `admin`. Die WebUI zeigt
    // genau die gelieferte Antwort und filtert nicht clientseitig.
    const rows = data.items.map(renderRecord);
    recordsBody.replaceChildren(...rows);
    recordsTitle.textContent =
      rows.length > USER_HISTORY_LIMIT
        ? `Berechnungsverlauf (Admin-Ansicht, bis ${ADMIN_HISTORY_LIMIT})`
        : "Letzte 10 Berechnungen";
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
          credentials: "same-origin",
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
      if (isUnauthorized(response)) {
        redirectToLogin();
        return;
      }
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
