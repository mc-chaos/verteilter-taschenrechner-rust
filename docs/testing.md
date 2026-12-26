# Teststrategie

[README.md](../README.md) → [docs/index.md](index.md) → **testing.md**

Tests prüfen den fachlichen Vertrag aus [SPECS.md](SPECS.md). Neue nicht-triviale
Logik erhält zuerst einen reproduzierbaren roten Test, dann die minimale
Implementierung, danach Refactoring. Testdateien unter `tests/` gehören der
Rolle `prover`; das Workspace-Manifest `tests/Cargo.toml` gehört dem Smith.
Das Frontend verwendet den gRPC-Client; der Backend-SOAP-Endpunkt bleibt
zusätzlich verfügbar, wird von diesem Client aber nicht aufgerufen.

## Ebenen

### Unit-Tests

Prüfen isolierte Logik und Fehlerfälle:

- Dezimalmantisse, Skala, Präzision 60, Rundung, Quantisierung und
  Festkommaformat.
- Operandenvalidierung, Operatoren, Zahlenbereich, Nachkommastellen und
  Null-Regel.
- OTel-Kontext, Traceparent und Span-Link-Helfer.
- Worker-Semaphore und Pending-Limit; Fehlerpfade für DB und Redis.
- Formatierung von UTC-Zeitstempeln.

### Integrationstests

Prüfen die Verträge zwischen Komponenten und kontrollierten externen Grenzen:

- Frontend-gRPC-Aufruf an den Backend-Service → Worker → DB-Commit vor
  Stream-Publikation.
- Backend-gRPC-Annahme mit `status="accepted"`, `INVALID_ARGUMENT`,
  `UNAUTHENTICATED`, `UNAVAILABLE`, `RESOURCE_EXHAUSTED` und Größenlimit.
- Protobuf-Schema und Feldnummern aus `proto/calculator.proto`.
- `tests/tests/backend_grpc.rs` enthält elf Tests, darunter die Ablehnung
  einer nicht-UUID-`calculation_id` mit `INVALID_ARGUMENT`, bevor sie an den
  Worker weitergereicht wird.
- `tests/tests/frontend_grpc_client.rs` prüft unter anderem die Protobuf-
  Requestfelder, Bearer- und `traceparent`-Metadaten sowie die Abbildung der
  gRPC-Fehler auf REST-Fehler.
- DB-Ausfall nach Annahme als Stream-Fehler und HTTP `502`.
- Stream-Timeout als HTTP `504`, Redis-Ausfall als HTTP `502`.
- Verlauf mit zehn neuesten Einträgen und Zeitstempel-/Ergebnisidentität.
- `traceparent` wird vom Frontend als gRPC-Metadatum gesendet; der Backend-
  gRPC-Handler übernimmt es derzeit nicht in den Worker-Kontext. Tests prüfen
  die Client-Metadaten, nicht eine durchgängige gRPC-Trace-Korrelation.
- Metriken, Logs und OTLP-Gateway.
- Health-/Readiness-Antworten und Probe-Filter.

Externe Dienste dürfen durch deterministische Fakes oder kontrollierte
Testinstanzen ersetzt werden. Die zu prüfende Schnittstelle bleibt echt.

### End-to-End-Tests

Prüfen den nutzerrelevanten Ablauf über die WebUI und den gestarteten
Compose-Stack ausschließlich über den konfigurierten WebUI-Port
(`WEBUI_PORT` aus der gemeinsamen `config/local-secrets.conf` des
Haupt-Checkouts, Standard `8140` per HTTPS); die E2E-Basis-URL wird
von `scripts/run-e2e.sh` entsprechend gesetzt. Pflichtwerte für
Login und Backend-API lässt das Skript fehlschlagen statt still zu
überspringen, und die CA-Root für die Health-Wartezeit kommt aus
dem `step-ca`-Container. Die M11-Abnahme (`TASK-33.9`) umfasst
28 E2E-Tests:

- `/api/health` und Collector-Readiness.
- Horizontale Zweiteilung, Eingabe, Operatorauswahl und Ergebnis.
- `+`, `-`, `*`, `/`, Dezimalgenauigkeit sowie mehr als zehn Berechnungen.
- Genau zehn neueste Historieneinträge mit Zeitstempeln.
- Division durch Null wird clientseitig gesperrt und erzeugt keinen Eintrag.
- OTel-Zähler melden angenommene Spans, Metrikpunkte und LogRecords;
  fehlgeschlagene Span-Exporte bleiben null.
- Browser sendet für eine Berechnungsinteraktion einen OTLP-POST mit den
  Interaktions-, Berechnungs- und Verlaufsspans derselben Trace-ID.
- Browser-Login über die Rauthy-Seite, Session-Cookie und Logout.
- Rollen und Eigentum: `user` sieht nur die neuesten 10 eigenen
  Einträge, `admin` die Union (höchstens 30 Zeilen); fremde und
  fehlende Einträge antworten einheitlich `404` ohne
  Existenz-Offenbarung.
- Ohne Session antworten API und OTLP-Pfade mit `401`; nur
  `/healthz` und `/api/health` bleiben offen.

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
