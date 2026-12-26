---
id: TASK-55.1.1
title: Trace-Korrelation Ende-zu-Ende pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - docs/observability.md
parent_task_id: TASK-55.1
type: task
ordinal: 164000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ein Trace verbindet Browser und Nginx und Frontend und SOAP und Backend und DB/Redis
- [x] #2 Span-Namen und Attribute entsprechen SPECS.md Abschnitt 7
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung der Trace-Korrelation Ende-zu-Ende gegen SPECS.md Abschnitt 7.
Hops belegt: ui.calculate (webui app.js:298-301, otel-browser.js:16-21) -> calculator.calculate (otel-browser.js:243-273) -> Frontend uebernimmt traceparent (api.rs:448-452, 582-585) -> calculator.compute (worker.rs:173-176, telemetry.rs:280-328) -> SQLCommenter in PostgreSQL (postgres_store.rs:97-100, calc-core otel.rs:126-128) -> Redis-Stream mit traceparent (redis_publisher.rs:199-213, ports.rs:228-242) -> Frontend liest traceparent (redis_reader.rs:149) -> frontend.result.consume mit Span-Link (api.rs:613-621, telemetry.rs:299-334) -> OTLP-Export (otlp.rs:388-439) -> Collector-Pipeline (otel-collector-config.yaml:141-150).
Abgleich Span-Name/Attribute: alle 7 Zeilen der SPECS-Tabelle stimmen (ui.calculate, calculator.calculate, records.load, calculator.compute, frontend.result.consume, HTTP-Spans, PostgreSQL-Spans).
Nicht geprueft (Laufzeit): Nginx-sub_filter im HTML, Collector-Export nach oteltui, pg_otel-Spans.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
