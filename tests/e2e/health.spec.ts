import { expect, test } from "@playwright/test";

// docs/testing.md (End-to-End): `/api/health` und Collector-Readiness.
// docs/SPECS.md §3: acht Felder in dieser Reihenfolge, HTTP 200 genau dann,
// wenn Datenbank und Redis erreichbar sind; der Collector bleibt separat.
// docs/observability.md: collector_healthy sowie die Signalzähler.

test.describe("Health und Collector-Readiness", () => {
  test("GET /api/health liefert die acht Felder in Vertragsreihenfolge", async ({ request }) => {
    const response = await request.get("/api/health");
    expect(response.status()).toBe(200);

    const text = await response.text();
    expect(text).toMatch(
      /^\{"status":"(ok|degraded)","db":"(ok|down)","mq":"(ok|down)","collector_healthy":(true|false),"accepted_spans":\d+,"failed_spans":\d+,"accepted_metric_points":\d+,"accepted_log_records":\d+\}$/,
    );

    const health = JSON.parse(text);
    expect(health.status).toBe("ok");
    expect(health.db).toBe("ok");
    expect(health.mq).toBe("ok");
  });

  test("Collector ist im laufenden Stack erreichbar", async ({ request }) => {
    const health = await (await request.get("/api/health")).json();
    expect(health.collector_healthy).toBe(true);
    expect(health.failed_spans).toBe(0);
    expect(typeof health.accepted_spans).toBe("number");
    expect(typeof health.accepted_metric_points).toBe("number");
    expect(typeof health.accepted_log_records).toBe("number");
  });

  test("GET /healthz ist Liveness ohne Abhängigkeiten", async ({ request }) => {
    const response = await request.get("/healthz");
    expect(response.status()).toBe(200);
    expect((await response.text()).trim()).toBe("ok");
  });
});
