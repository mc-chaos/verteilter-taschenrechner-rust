---
id: TASK-11.2.1.1
title: Nginx-HTML-TraceID und Browser-Propagation vereinheitlichen
status: Done
assignee: []
created_date: '2026-12-13 11:49'
updated_date: '2026-12-13 12:39'
labels: []
dependencies: []
references:
  - docs/SPECS.md
documentation:
  - docs/observability.md
parent_task_id: TASK-11.2.1
type: feature
ordinal: 30000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Nginx-HTML und Browser verwenden dieselbe TraceID
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-13 12:39
---
Nginx injiziert den Seiten-Trace (Trace-ID + Span-ID) in das Meta-Element; das Browser-JS übernimmt ihn beim Start in den globalen Trace-Kontext. Jeder Request ohne expliziten Parent erbt daraus die Trace-ID, die Span-Parent-Verknüpfung bleibt erhalten. Zusätzlich propagieren Frontend/Backend den traceparent in die OTel-Spans (Frontend-Consume, Backend-Compute) und per SQLCommenter an PostgreSQL (Backend-Insert, Verlauf-Read). Redis-Stream trägt den traceparent weiterhin als Span-Link. Verifikation: cargo fmt/clippy/test --workspace, tests/Cargo.toml, bats webui_ui/webui_nginx, Node-Verhaltenscheck des Browser-Kontexts.
---
<!-- COMMENTS:END -->
