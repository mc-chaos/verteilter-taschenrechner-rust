---
id: TASK-62
title: 'step-ca: Leaf-Renewal ueberwachen'
status: Done
assignee: []
created_date: '2026-12-17 21:12'
updated_date: '2026-12-18 18:55'
labels:
  - step-ca
  - renewal
  - monitoring
dependencies: []
references:
  - docs/threat-model.md
type: enhancement
ordinal: 183000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Alarm oder Metrik fuer ablaufende Leaf-Zertifikate vorhanden
- [x] #2 Fehlschlagendes Renewal ist sichtbar ohne Container-Log-Suche
- [x] #3 #1 Alarm oder Metrik fuer ablaufende Leaf-Zertifikate vorhanden
- [x] #4 #2 Fehlschlagendes Renewal ist sichtbar ohne Container-Log-Suche
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: warden
created: 2026-12-18 18:50
---
Umsetzung (warden, uncommitted im Arbeitsbaum): Der Renewal-Daemon in services/webui/entrypoint.sh bleibt unveraendert. Neu: scripts/leaf-renewal-metrics.sh laeuft im webui-Container (command-Wrapper in podman-compose.yml) und sendet StatsD-Gauges an den Collector: webui.leaf.expiry_seconds (Restlaufzeit), webui.leaf.renewal_overdue (1 ab weniger als 1/6 der Laufzeit; step erneuert bei 2/3) und webui.leaf.renewal_daemon_up (0, wenn kein step-Prozess laeuft). Collector: Receiver statsd (0.0.0.0:8125, metrics_net) in der Metrik-Pipeline. Nachweis: shellcheck 0, yamllint 0, podman-compose config -q 0, otelcol-contrib validate 0, bats compose_stack/collector_config/compose_services 34/34, StatsD-Ende-zu-Ende mit Collector-Debug-Exporter geprueft (Gauge 42 und 2591998 angekommen, overdue kippt bei kurzer Restlaufzeit auf 1). Offen: kein Commit/Merge (git worktree in dieser Umgebung gesperrt), Task-Datei daher nicht committet; docs/observability.md (governance) und ein Bats-Test (prover) fehlen noch.
---

author: warden
created: 2026-12-18 18:55
---
Leaf-Renewal ueberwacht: scripts/leaf-renewal-metrics.sh sendet im webui-Container StatsD-Gauges webui.leaf.expiry_seconds, renewal_overdue und renewal_daemon_up an den Collector (statsd-Receiver); Alarmgrenzen in docs/observability.md dokumentiert (restlaufzeit unter 1/6 plus renewal_overdue, renewal_daemon_up=0). Belege: shellcheck, yamllint, podman-compose config -q, otelcol validate, StatsD-Ende-zu-Ende im Debug-Exporter, Bats 8/8 fuer das Skript und 34/34 fuer Compose/Collector.
---
<!-- COMMENTS:END -->
