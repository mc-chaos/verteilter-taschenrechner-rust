import { expect, test } from "@playwright/test";
import type { APIRequestContext } from "@playwright/test";
import { submitCalculation } from "./support";

// docs/testing.md (End-to-End): OTel-Zähler melden angenommene Spans,
// Metrikpunkte und LogRecords; fehlgeschlagene Span-Exporte bleiben null.
// Der Browser sendet für eine Berechnungsinteraktion einen OTLP-POST mit den
// Interaktions-, Berechnungs- und Verlaufsspans derselben Trace-ID.
// docs/observability.md: Health weist die Zähler aus; der E2E-Ablauf verlangt
// angenommene Traces, Metrikpunkte und LogRecords sowie failed_spans == 0.

const REQUIRED_SPANS = ["ui.calculate", "calculator.calculate", "records.load"];

interface OtlpAttribute {
  key: string;
  value: { stringValue?: string; intValue?: string; doubleValue?: number };
}

interface OtlpSpan {
  name: string;
  traceId: string;
  attributes?: OtlpAttribute[];
}

interface OtlpMetric {
  name: string;
  unit?: string;
  gauge?: { dataPoints?: Array<{ asDouble?: number; attributes?: OtlpAttribute[] }> };
}

function spansOf(payload: unknown): OtlpSpan[] {
  const spans: OtlpSpan[] = [];
  const resourceSpans = (payload as { resourceSpans?: Array<Record<string, unknown>> })
    ?.resourceSpans;
  for (const resourceSpan of resourceSpans ?? []) {
    const scopeSpans = resourceSpan.scopeSpans as Array<{ spans?: OtlpSpan[] }> | undefined;
    for (const scopeSpan of scopeSpans ?? []) {
      spans.push(...(scopeSpan.spans ?? []));
    }
  }
  return spans;
}

function metricsOf(payload: unknown): OtlpMetric[] {
  const metrics: OtlpMetric[] = [];
  const resourceMetrics = (payload as { resourceMetrics?: Array<Record<string, unknown>> })
    ?.resourceMetrics;
  for (const resourceMetric of resourceMetrics ?? []) {
    const scopeMetrics = resourceMetric.scopeMetrics as
      | Array<{ metrics?: OtlpMetric[] }>
      | undefined;
    for (const scopeMetric of scopeMetrics ?? []) {
      metrics.push(...(scopeMetric.metrics ?? []));
    }
  }
  return metrics;
}

async function health(request: APIRequestContext) {
  return (await request.get("/api/health")).json();
}

test.describe("Observability end-to-end", () => {
  test("eine Interaktion sendet die drei Spans gemeinsam mit einer Trace-ID", async ({ page }) => {
    const tracePayloads: OtlpSpan[][] = [];
    page.on("request", (request) => {
      if (
        request.method() === "POST" &&
        new URL(request.url()).pathname === "/otel/v1/traces"
      ) {
        try {
          tracePayloads.push(spansOf(request.postDataJSON()));
        } catch {
          // Kein JSON-Body: für diesen Test nicht relevant.
        }
      }
    });

    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
    tracePayloads.length = 0;

    await submitCalculation(page, "2", "+", "3");

    await expect
      .poll(
        () =>
          tracePayloads.filter((spans) =>
            REQUIRED_SPANS.every((name) => spans.some((span) => span.name === name)),
          ).length,
        { timeout: 15_000 },
      )
      .toBe(1);

    const interaction = tracePayloads.find((spans) =>
      REQUIRED_SPANS.every((name) => spans.some((span) => span.name === name)),
    )!;
    const traceIds = new Set(
      interaction
        .filter((span) => REQUIRED_SPANS.includes(span.name))
        .map((span) => span.traceId),
    );
    expect(traceIds.size).toBe(1);
    expect([...traceIds][0]).toMatch(/^[0-9a-f]{32}$/);
  });

  test("Browser-Spans tragen HTTP-Attribute, die Metrik die Einheit ms", async ({ page }) => {
    const tracePayloads: OtlpSpan[][] = [];
    const metricPayloads: OtlpMetric[][] = [];
    page.on("request", (request) => {
      const path = new URL(request.url()).pathname;
      try {
        if (request.method() === "POST" && path === "/otel/v1/traces") {
          tracePayloads.push(spansOf(request.postDataJSON()));
        }
        if (request.method() === "POST" && path === "/otel/v1/metrics") {
          metricPayloads.push(metricsOf(request.postDataJSON()));
        }
      } catch {
        // Kein JSON-Body: für diesen Test nicht relevant.
      }
    });

    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
    tracePayloads.length = 0;
    metricPayloads.length = 0;

    await submitCalculation(page, "6", "*", "7");

    await expect
      .poll(() => metricPayloads.flat().length, { timeout: 15_000 })
      .toBeGreaterThan(0);

    // Kein Attribut ist leer; die HTTP-Spans nennen Methode, Pfad und Status.
    const spans = tracePayloads.flat();
    for (const span of spans) {
      for (const attribute of span.attributes ?? []) {
        expect(attribute.key).not.toBe("");
        const value =
          attribute.value.stringValue ??
          attribute.value.intValue ??
          attribute.value.doubleValue;
        expect(value, `Attribut ${attribute.key} von ${span.name}`).not.toBeUndefined();
        expect(String(value)).not.toBe("");
      }
    }
    const calculateSpan = spans.find((span) => span.name === "calculator.calculate")!;
    const calculateAttributes = Object.fromEntries(
      (calculateSpan.attributes ?? []).map((attribute) => [
        attribute.key,
        attribute.value.stringValue ?? attribute.value.intValue,
      ]),
    );
    expect(calculateAttributes["http.request.method"]).toBe("POST");
    expect(calculateAttributes["url.path"]).toBe("/api/calculate");
    expect(calculateAttributes["http.response.status_code"]).toBe("200");

    const historySpan = spans.find((span) => span.name === "records.load")!;
    const historyAttributes = Object.fromEntries(
      (historySpan.attributes ?? []).map((attribute) => [
        attribute.key,
        attribute.value.stringValue ?? attribute.value.intValue,
      ]),
    );
    expect(historyAttributes["http.request.method"]).toBe("GET");
    expect(historyAttributes["url.path"]).toBe("/api/history");

    const interactionMetric = metricPayloads
      .flat()
      .find((metric) => metric.name === "webui.interaction.duration_ms")!;
    expect(interactionMetric.unit).toBe("ms");
    const point = interactionMetric.gauge?.dataPoints?.[0]!;
    expect(typeof point.asDouble).toBe("number");
    expect(point.asDouble!).toBeGreaterThanOrEqual(0);
    expect(point.attributes).toContainEqual({
      key: "interaction.name",
      value: { stringValue: "ui.calculate" },
    });
  });

  test("Health-Zähler belegen angenommene Signale ohne fehlgeschlagene Spans", async ({
    page,
    request,
  }) => {
    const before = await health(request);

    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
    await submitCalculation(page, "4", "-", "1");

    await expect
      .poll(
        async () => {
          const current = await health(request);
          return (
            current.accepted_spans > before.accepted_spans &&
            current.accepted_metric_points > before.accepted_metric_points &&
            current.accepted_log_records > before.accepted_log_records
          );
        },
        { timeout: 15_000 },
      )
      .toBe(true);

    const after = await health(request);
    expect(after.failed_spans).toBe(0);
  });

  test("ein vom Collector abgewiesener OTLP-Export zählt nicht als angenommen", async ({
    request,
  }) => {
    // Abwarten, damit späte keepalive-Exporte vorheriger Tests die Differenz
    // nicht verfälschen.
    await new Promise((resolve) => setTimeout(resolve, 500));
    const before = await health(request);

    const response = await request.post("/otel/v1/traces", {
      headers: { "Content-Type": "application/json" },
      data: '{"resourceSpans":"nope"}',
    });
    expect(response.status()).toBeGreaterThanOrEqual(400);
    expect(response.status()).toBeLessThan(500);

    const after = await health(request);
    expect(after.accepted_spans, "ein 4xx ist kein angenommener Span").toBe(
      before.accepted_spans,
    );
    expect(after.failed_spans, "die Abweisung muss im Fehlerzähler sichtbar sein").toBe(
      before.failed_spans + 1,
    );
  });
});
