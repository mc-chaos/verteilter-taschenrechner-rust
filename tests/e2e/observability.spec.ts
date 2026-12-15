import { expect, test } from "@playwright/test";
import type { APIRequestContext, Page } from "@playwright/test";
import { loginAs } from "./auth-support";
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
  parentSpanId?: string;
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

// Der dynamische Import liefert dieselbe Modulinstanz, die app.js geladen hat,
// also denselben globalen Trace-Zustand der WebUI.
async function currentTraceId(page: Page): Promise<string | null> {
  return page.evaluate(async () => {
    const modulePath = "/otel-browser.js";
    const traceModule = await import(modulePath);
    return traceModule.currentTraceContext()?.traceId ?? null;
  });
}

function traceIdOf(traceparent: string): string | undefined {
  return /^[0-9a-f]{2}-([0-9a-f]{32})-[0-9a-f]{16}-[0-9a-f]{2}$/.exec(
    traceparent.trim().toLowerCase(),
  )?.[1];
}

// Die UI-Prüfungen laufen als user2. user1 tragen bereits die Rechen- und
// Verlaufs-Specs, und die Meta-Trace-Prüfung soll eine eigene, kleine
// Historie sehen. admin scheidet aus, weil er die Union aller Nutzer liest
// (docs/SPECS.md §15) und damit fremde Einträge in die Seite mischt.
test.describe("Observability end-to-end im Browser", () => {
  test.beforeEach(async ({ page }) => {
    await loginAs(page, "user2");
  });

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

  // docs/observability.md: der Nginx-Seiten-Trace aus dem HTML ist die Wurzel;
  // jede Berechnung tauscht die Trace-ID global aus, und alle Spans eines
  // Durchlaufs (Interaktion, Berechnung, Verlauf) liegen in genau einer Trace.
  test("genau ein Trace pro Durchlauf, verwurzelt im Meta-Trace", async ({ page }) => {
    const tracePayloads: OtlpSpan[][] = [];
    const apiTraceparents: Array<{ path: string; traceparent: string }> = [];
    page.on("request", (request) => {
      const path = new URL(request.url()).pathname;
      const traceparent = request.headers()["traceparent"];
      if (traceparent && path.startsWith("/api/")) {
        apiTraceparents.push({ path, traceparent });
      }
      if (request.method() === "POST" && path === "/otel/v1/traces") {
        try {
          tracePayloads.push(spansOf(request.postDataJSON()));
        } catch {
          // Kein JSON-Body: für diesen Test nicht relevant.
        }
      }
    });

    await page.goto("/");
    const metaContent = (
      (await page.locator('meta[name="otel-traceparent"]').getAttribute("content")) ?? ""
    )
      .trim()
      .toLowerCase();
    const metaMatch = /^00-([0-9a-f]{32})-([0-9a-f]{16})-01$/.exec(metaContent);
    expect(metaMatch, `Meta-Traceparent im HTML: "${metaContent}"`).not.toBeNull();
    const pageTraceId = metaMatch![1];
    const pageSpanId = metaMatch![2];

    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");

    // Der erste Verlauf-Request erbt die Seiten-Trace und hängt am Span aus
    // dem Meta-Element: Nginx ist die Wurzel, nicht ein Browser-Zufallstrace.
    await expect
      .poll(
        () => tracePayloads.flat().filter((span) => span.name === "records.load").length,
        { timeout: 15_000 },
      )
      .toBe(1);
    const initialHistory = tracePayloads.flat().find((span) => span.name === "records.load")!;
    expect(initialHistory.traceId).toBe(pageTraceId);
    expect(initialHistory.parentSpanId).toBe(pageSpanId);

    async function runCalculation(
      operandA: string,
      operator: string,
      operandB: string,
    ): Promise<string> {
      tracePayloads.length = 0;
      apiTraceparents.length = 0;

      await submitCalculation(page, operandA, operator, operandB);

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
      // Genau eine Trace-ID für alle Spans des Durchlaufs.
      const traceIds = new Set(interaction.map((span) => span.traceId));
      expect(traceIds.size).toBe(1);
      const traceId = [...traceIds][0];
      expect(traceId).toMatch(/^[0-9a-f]{32}$/);

      // Nach dem globalen Austausch ist der Interaktions-Span eine neue Wurzel.
      expect(
        interaction.find((span) => span.name === "ui.calculate")!.parentSpanId,
      ).toBeUndefined();

      // Jeder API-Request des Durchlaufs trägt dieselbe Trace-ID im Header.
      expect(apiTraceparents.map((entry) => entry.path)).toEqual(
        expect.arrayContaining(["/api/calculate", "/api/history"]),
      );
      for (const entry of apiTraceparents) {
        expect(traceIdOf(entry.traceparent), `traceparent von ${entry.path}`).toBe(traceId);
      }

      // Der globale Kontext der WebUI ist auf diese Trace umgestellt.
      expect(await currentTraceId(page)).toBe(traceId);
      return traceId;
    }

    const firstTraceId = await runCalculation("2", "+", "3");
    expect(firstTraceId).not.toBe(pageTraceId);

    const secondTraceId = await runCalculation("6", "*", "7");
    expect(secondTraceId).not.toBe(firstTraceId);
    expect(secondTraceId).not.toBe(pageTraceId);
  });
});

// /api/health ist eine dokumentierte Ausnahme und ohne Session lesbar;
// /otel/v1/* verlangt dagegen eine Session. Ohne Login bleiben die globalen
// Zählerdifferenzen frei von zusätzlichen Browser-Spans.
test.describe("Collector ohne Browser-Session", () => {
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
    // /otel verlangt seit dem Auth-Fix eine Session: exakt 401 mit Challenge.
    // Ein beliebiger 4xx wäre auch ohne Auth grün und ist deshalb zu schwach.
    expect(response.status(), await response.text()).toBe(401);
    expect(
      response.headers()["www-authenticate"],
      "die 401-Antwort muss eine Bearer-Challenge tragen",
    ).toMatch(/^Bearer /);

    const after = await health(request);
    // Die Auth-Schicht weist vor dem OTLP-Handler ab; weder wird ein Span
    // angenommen noch als fehlgeschlagen gezählt.
    expect(after.accepted_spans, "ein 401 ist kein angenommener Span").toBe(
      before.accepted_spans,
    );
    expect(after.failed_spans, "ein 401 erreicht den OTLP-Handler nicht").toBe(
      before.failed_spans,
    );
  });
});
