---
id: TASK-48
title: 'OTLP-Exporter: Token-Provider statt statischem Bearer'
status: Done
assignee: []
created_date: '2026-12-17 20:23'
updated_date: '2026-12-18 18:29'
labels: []
dependencies: []
ordinal: 118000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Der Rust-SDK-Exporter in crates/calc-core/src/otlp.rs setzt den Collector-Token einmalig als statische gRPC-Metadaten (bearer_metadata/with_bearer). Die OTLP-Receiver des Collectors verlangen seit M11 OIDC; SDK-Exporter leben stundenlang, Tokens aber nur ca. 60 s - nach Ablauf verwirft der Collector die Signale (401). Ziel: Token-Provider, der per client_credentials ein Workload-Token (eigene Audience otlp-collector, minimaler Scope) holt, es bis kurz vor Ablauf cached und bei jedem Export den aktuellen Bearer setzt (tonic-Interceptor bzw. per-Request-Metadaten statt statischem MetadataMap); statischer Token bleibt nur Fallback fuer Werkzeuge ohne Provider. Abnahmekriterien: (1) Exporter erneuert den Token vor Ablauf, ein abgelaufener Token wird nie wiederverwendet; (2) beide Collector-Ports bleiben authentifiziert, keine Abschaltung der OIDC-Pruefung; (3) Unit-Test fuer Cache-/Ablaufslogik; (4) docs/observability.md beschreibt den Token-Provider statt der offenen Frage zu internen Produzenten.
<!-- SECTION:DESCRIPTION:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: smith
created: 2026-12-18 18:29
---
OTLP-Exporter holt das Bearer-Token jetzt ueber einen Token-Provider (TokenSource + CachedTokenProvider mit Ablauf-Cache und refresh_skew) statt eines statischen Werts; abgelaufene Tokens werden nie wiederverwendet, auch nicht bei fehlgeschlagener Erneuerung. Belegt durch tests/tests/otlp_token_provider.rs (vorher RED, jetzt gruen); Workspace-Tests, fmt und clippy gruen.
---
<!-- COMMENTS:END -->
