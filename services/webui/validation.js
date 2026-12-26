/**
 * Decimal validation shared by the browser UI and the unit tests.
 *
 * The module is written as a small UMD wrapper: Node's test runner loads it
 * with require(), the browser loads it as a module and reads the API from
 * globalThis.CalculatorValidation.
 */
(function (root, factory) {
  "use strict";

  const api = factory();
  if (typeof module === "object" && module.exports) {
    module.exports = api;
  }
  if (root) {
    root.CalculatorValidation = api;
  }
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  "use strict";

  const DECIMAL_PATTERN = /^[+-]?(?:\d+(?:\.\d{1,10})?|\.\d{1,10})$/;
  const MAX_ABSOLUTE_OPERAND = 10n ** 12n;
  const ZERO_DIVISOR_MESSAGE = "Null ist als Divisor nicht erlaubt.";
  const INVALID_OPERAND_MESSAGE =
    "Bitte gültige Dezimalzahlen mit höchstens zehn Nachkommastellen eingeben.";
  const RANGE_MESSAGE = "Der Wert muss zwischen −1 Billion und +1 Billion liegen.";

  function normalizeDecimal(value) {
    return String(value).trim().replace(",", ".");
  }

  function magnitudeExceedsLimit(normalized) {
    const unsigned = normalized.replace(/^[+-]/, "");
    const [integerPart, fractionPart = ""] = unsigned.split(".");
    const integer = BigInt(integerPart === "" ? "0" : integerPart);

    if (integer > MAX_ABSOLUTE_OPERAND) {
      return true;
    }
    return integer === MAX_ABSOLUTE_OPERAND && /[1-9]/.test(fractionPart);
  }

  function checkOperand(raw) {
    const normalized = normalizeDecimal(raw);
    if (!DECIMAL_PATTERN.test(normalized)) {
      return { ok: false, error: INVALID_OPERAND_MESSAGE };
    }
    if (magnitudeExceedsLimit(normalized)) {
      return { ok: false, error: RANGE_MESSAGE };
    }
    return { ok: true, value: normalized };
  }

  function isZero(normalized) {
    return !/[1-9]/.test(normalized);
  }

  function validateOperands(rawFirst, rawSecond, operator) {
    const first = checkOperand(rawFirst);
    if (!first.ok) {
      return {
        ok: false,
        error: first.error,
        first: normalizeDecimal(rawFirst),
        second: normalizeDecimal(rawSecond),
      };
    }

    const second = checkOperand(rawSecond);
    if (!second.ok) {
      return {
        ok: false,
        error: second.error,
        first: first.value,
        second: normalizeDecimal(rawSecond),
      };
    }

    if (operator === "/" && isZero(second.value)) {
      return {
        ok: false,
        error: ZERO_DIVISOR_MESSAGE,
        first: first.value,
        second: second.value,
      };
    }

    return { ok: true, first: first.value, second: second.value };
  }

  return { ZERO_DIVISOR_MESSAGE, normalizeDecimal, validateOperands };
});
