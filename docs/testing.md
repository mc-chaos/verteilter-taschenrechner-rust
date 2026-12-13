# Teststrategie

[README.md](../README.md) → [docs/index.md](index.md) → **testing.md**

Tests prüfen den fachlichen Vertrag aus [SPECS.md](SPECS.md). Neue nicht-triviale
Logik erhält zuerst einen reproduzierbaren roten Test, dann die minimale
Implementierung, danach Refactoring. Testdateien unter `tests/` gehören der
Rolle `prover`; das Workspace-Manifest `tests/Cargo.toml` gehört dem Smith.

## Ebenen

### Unit-Tests

Prüfen isolierte Logik und Fehlerfälle:

- Dezimalmantisse, Skala, Präzision 60, Rundung, Quantisierung und
  Festkommaformat.
- Operandenvalidierung, Operatoren, Zahlenbereich, Nachkommastellen und
  Null-Regel.
- SOAP-Envelope, Namespace, Feldreihenfolge, Faults, WSDL-Struktur,
  `DOCTYPE`-/externe-Entitäten-Abwehr und 64-KiB-Grenze.
- OTel-Kontext, Traceparent und Span-Link-Helfer.
- Worker-Semaphore und Pending-Limit; Fehlerpfade für DB und Redis.
- Formatierung von UTC-Zeitstempeln.

### Integrationstests

Prüfen die Verträge zwischen Komponenten und kontrollierten externen Grenzen:

- REST-Request → SOAP-Client → SOAP-Server/Worker → DB-Commit vor Stream-
  Publikation → `XREAD` → REST-Antwort.
- SOAP `202`-Annahme, Client-Fault, Server-Fault, Größenlimit und WSDL.
- DB-Ausfall nach Annahme als Stream-Fehler und HTTP `502`.
- Stream-Timeout als HTTP `504`, Redis-Ausfall als HTTP `502`.
- Verlauf mit zehn neuesten Einträgen und Zeitstempel-/Ergebnisidentität.
- Trace-Kontext über SOAP und Stream-Link, Metriken, Logs und OTLP-Gateway.
- Health-/Readiness-Antworten und Probe-Filter.

Externe Dienste dürfen durch deterministische Fakes oder kontrollierte
Testinstanzen ersetzt werden. Die zu prüfende Schnittstelle bleibt echt.

### End-to-End-Tests

Prüfen den nutzerrelevanten Ablauf über die WebUI und den gestarteten
Compose-Stack ausschließlich über den konfigurierten WebUI-Port
(`WEBUI_PORT` aus `config/local-secrets.conf`, Standard `8080`); die
E2E-Basis-URL wird von `scripts/run-e2e.sh` entsprechend gesetzt:

- `/api/health` und Collector-Readiness.
- Horizontale Zweiteilung, Eingabe, Operatorauswahl und Ergebnis.
- `+`, `-`, `*`, `/`, Dezimalgenauigkeit sowie mehr als zehn Berechnungen.
- Genau zehn neueste Historieneinträge mit Zeitstempeln.
- Division durch Null wird clientseitig gesperrt und erzeugt keinen Eintrag.
- OTel-Zähler melden angenommene Spans, Metrikpunkte und LogRecords;
  fehlgeschlagene Span-Exporte bleiben null.
- Browser sendet für eine Berechnungsinteraktion einen OTLP-POST mit den
  Interaktions-, Berechnungs- und Verlaufsspans derselben Trace-ID.

### Shell-Tests

Bats-Tests decken Doctor- und Hook-Verhalten ab. Der konkrete Rust-Testdateiname
für die Bats-Suite ist in `AGENTS.md` als `tests/unit` festgelegt.
Ergänzend decken `tests/unit/db_otel.bats` (pg_otel-Extension,
Monitoring-Rolle und idempotentes Passwort-Rewrite, pg_otel-Flags),
`tests/unit/stack_up.bats` (Fail-fast bei bestehendem Volume ohne
Extension oder Monitoring-Rolle beziehungsweise mit fehlschlagendem
TCP-Login der Monitoring-Rolle) und `tests/unit/db_init_runtime.bats`
(echter Container-Start mit Init-Hook) die Datenbank-Initialisierung
ab.

## Test- und Nachweisregeln

- Der rote Test muss vor der Implementierung ausgeführt und mit Befehl,
  Exit-Code und relevanter Fehlermeldung im Task-Nachweis festgehalten werden.
- Bei einem neu angelegten Crate werden Tests zuerst angelegt und ausgeführt;
  der fehlende Crate-Code führt typischerweise zunächst zu einem
  Kompilierfehler. Der Ablauf wird versioniert nachgewiesen.
- Testdaten sind deterministisch und synthetisch; Secrets sind ausgeschlossen.
- Tests kontrollieren ihre Voraussetzungen selbst und hängen nicht still von
  lokalem Zustand ab.
- Ein Gate-Nachweis nennt tatsächlichen Befehl, Exit-Code, aussagekräftige
  Ausgabe und die zuletzt geänderte Revision der geprüften Dateien. Ändert sich
  eine geprüfte Datei, wird der Nachweis erneuert.
- Nachweise und Voten stehen als Kommentare im Backlog-Task;
  ein Verzeichnis `docs/nachweise/` existiert im Repository
  nicht.
- Eine Coverage-Mindestschwelle ist in der Quelle nicht festgelegt.
  Eine Coverage-Ausnahme braucht eine dokumentierte Entscheidung.

## Pflichtläufe

Die vorgeschriebenen Merge-Prüfungen stehen in [quality.md](quality.md) und
`AGENTS.md`, Abschnitt 5. Für alle Cargo-Befehle wird ausschließlich
`scripts/cargo.sh` verwendet.
