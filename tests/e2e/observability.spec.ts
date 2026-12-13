import { expect, test } from "@playwright/test";
import { submitCalculation } from "./support";

// docs/testing.md (End-to-End): OTel-Zähler melden angenommene Spans,
// Metrikpunkte und LogRecords; fehlgeschlagene Span-Exporte bleiben null.
// Der Browser sendet für eine Berechnungsinteraktion einen OTLP-POST mit den
// Interaktions-, Berechnungs- und Verlaufsspans derselben Trace-ID.
// docs/observability.md: Health weist die Zähler aus; der E2E-Ablauf verlangt
// angenommene Traces, Metrikpunkte und LogRecords sowie failed_spans == 0.

const REQUIRED_SPANS = ["ui.calculate", "calculator.calculate", "records.load"];

interface OtlpSpan {
  name: string;
  traceId: string;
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

  test("Health-Zähler belegen angenommene Signale ohne fehlgeschlagene Spans", async ({
    page,
    request,
  }) => {
    const before = await (await request.get("/api/health")).json();

    await page.goto("/");
    await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
    await submitCalculation(page, "4", "-", "1");

    await expect
      .poll(
        async () => {
          const health = await (await request.get("/api/health")).json();
          return (
            health.accepted_spans > before.accepted_spans &&
            health.accepted_metric_points > before.accepted_metric_points &&
            health.accepted_log_records > before.accepted_log_records
          );
        },
        { timeout: 15_000 },
      )
      .toBe(true);

    const after = await (await request.get("/api/health")).json();
    expect(after.failed_spans).toBe(0);
  });
});
