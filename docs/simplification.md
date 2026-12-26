# Vereinfachung und Beschleunigung

Diese Datei sammelt Vorschläge, wie der Code einfacher und schneller werden
kann, **ohne** die Service-, Netz- oder Schnittstellenstruktur zu ändern.
Grundlage sind die statisch belegten Analysen aus `TASK-58.1.1`
(Hotspots je Service) und `TASK-58.1.2` (Redundanz zwischen Services und
Crates). Kein Vorschlag entfernt einen Service oder ein Netz.

Jeder Vorschlag nennt Kandidat, Beleg, erwartete Wirkung, Aufwand, Risiko,
Messkriterium und Status. Wo eine Wirkung erst gemessen werden muss, steht
das Messkriterium und **kein** Ergebnis. Aufwand und Risiko sind als
`niedrig`, `mittel` oder `hoch` angegeben; der Status ist `vorgeschlagen`
oder `zurueckgestellt`. Zeilenangaben sind gegen den Stand dieses Branches
geprüft.

## R-01 Telemetrie-Grundgerüst

**Kandidat:** Histogramm, Momentaufnahme, Perzentil-Schätzung und
Span-Puffer als gemeinsamer kleiner Baustein in `calc-core`
(`calc_core::telemetry`), ohne OTel-Export. Die Dienste behalten ihre
eigenen Metriknamen und Aufzeichnungsfunktionen.

**Beleg:** `services/frontend/src/telemetry.rs:82-283`,
`services/backend/src/telemetry.rs:79-320`. Beide Dateien enthalten
`HistogramSnapshot`, `Histogram` und `SpanBuffer` nahezu identisch.

**Erwartete Wirkung:** Eine Implementierung statt zwei; Korrekturen an
Perzentil-Schätzung und Puffer-Grenze wirken in beiden Diensten gleich.

**Aufwand:** mittel
**Risiko:** niedrig

**Messkriterium:** `scripts/cargo.sh test --workspace` bleibt grün; die
bestehenden Telemetrie-Snapshots ändern sich nicht; jeder der drei Typen ist
danach genau einmal definiert (`grep`).

**Status:** `vorgeschlagen`

## R-02 Redis-Stream-Protokollwissen

**Kandidat:** Protokollkonstanten zentralisieren: Stream-Key-Präfix
`calc:result:`, `XREAD COUNT 1 BLOCK 5000`, `XADD MAXLEN 1`, `EXPIRE 60`
sowie die Feldnamen `status`, `calculation_id`, `operand_a`, `operator`,
`operand_b`, `result`, `created_at`, `traceparent`.

**Beleg:** `services/backend/src/adapters/redis_publisher.rs:216-219`
(Stream-Key), `services/frontend/src/redis_reader.rs:15-27`
(XREAD-Argumente), `services/backend/src/ports.rs:196-242` (Stream-Felder),
`services/frontend/src/redis_reader.rs:129-154` (Feldauswertung).

**Erwartete Wirkung:** Publisher und Reader leiten Key-Format, Feldnamen und
Kommandoparameter aus einer Quelle ab; eine Änderung läuft nicht auseinander.

**Aufwand:** niedrig
**Risiko:** niedrig

**Messkriterium:** Jede Protokollkonstante ist genau einmal definiert
(`grep`); die Redis- und Stream-Tests bleiben grün.

**Status:** `vorgeschlagen`

## R-03 Null-Divisions-Meldung und -Prüfung

**Kandidat:** Meldungstext und Prüfung „Divisor ist Null" je Sprache aus
einer Quelle ableiten. Rust: Text aus `calc-core`, Prüfung über eine
gemeinsame Funktion statt einer eigenen Bedingung in `api.rs`. JavaScript:
`app.js` nutzt die exportierte Meldung und Prüfung aus `validation.js`.

**Beleg:** `crates/calc-core/src/error.rs:31` (Meldung; Analyse:
`49-52`), `services/frontend/src/api.rs:35` (Meldung) und `:518-520`
(Prüfung), `services/webui/validation.js:23` (Meldung) und `:77-85`
(Prüfung), `services/webui/app.js:13` (Meldung) und `:65-78` (Prüfung),
`services/backend/src/domain.rs:86-90` (Prüfung).

**Erwartete Wirkung:** Text und Regel können innerhalb einer Sprache nicht
auseinanderlaufen; die WebUI zeigt dieselbe Meldung wie API und Validierung.

**Aufwand:** mittel
**Risiko:** mittel

**Messkriterium:** Jeder Meldungstext ist je Sprache an genau einer Stelle
definiert (`grep`); die Rust-Tests, `bats tests/unit` und die
Playwright-E2E-Tests bleiben grün.

**Status:** `vorgeschlagen`

Hinweis: Die Duplikation zwischen Rust und JavaScript bleibt bestehen; sie
lässt sich nach derzeitiger Einschätzung nur über Wasm oder Codegen
vereinheitlichen (siehe zurückgestellte Kandidaten).

## R-04 ISO8601-SQL-Ausdruck

**Kandidat:** Den Ausdruck
`to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')`
als eine SQL-Konstante (zum Beispiel `CREATED_AT_ISO8601_SQL`) an einer
Stelle führen und in Backend und Frontend verwenden.

**Beleg:** `services/backend/src/adapters/postgres_store.rs:95`, `:118`,
`:171`, `:188`; `services/frontend/src/db_reader.rs:17`, `:26`, `:43`,
`:56`.

**Erwartete Wirkung:** Ein Zeitformat für alle Abfragen; eine Formatänderung
ist ein Edit statt vier bis acht.

**Aufwand:** niedrig
**Risiko:** niedrig

**Messkriterium:** Der Ausdruck ist genau einmal definiert (`grep`); die
DB- und Historien-Tests bleiben grün.

**Status:** `vorgeschlagen`

## H-BE-1 Redis-Verbindung je Publish

**Kandidat:** Jeder Publikationsversuch baut eine frische Verbindung auf,
authentifiziert sie und prüft sie mit `PING`. Stattdessen eine
wiederverwendete Multiplexed-Verbindung mit kontrollierter Erneuerung bei
Fehlern nutzen.

**Beleg:** `services/backend/src/adapters/redis_publisher.rs:52-149`
(vgl. den Kommentar „Jeder Versuch nutzt eine frische Verbindung.").

**Erwartete Wirkung:** Weniger Verbindungsaufbauten (`AUTH`, `PING`) und
kürzere Publish-Latenz, sofern die Messung den Verbindungsaufbau als
Anteil zeigt.

**Aufwand:** mittel
**Risiko:** mittel

**Messkriterium:** Zuerst messen: Verbindungsaufbauten je Publish und
Latenz (p50/p95) unter Last. Nach der Änderung dieselbe Messung; Erfolg nur,
wenn die Latenz sinkt, ohne dass die Fehlerrate steigt.

**Status:** `vorgeschlagen` (Messung zuerst)

## H-CORE-1 BigInt-Allokationen

**Kandidat:** `pow10` baut die Zehnerpotenz durch wiederholte
Multiplikation; `round_divide` klont Beträge. Zehnerpotenzen wiederverwenden
und Klone vermeiden.

**Beleg:** `crates/calc-core/src/decimal.rs:195-247` (`div`, `quantize`),
`crates/calc-core/src/decimal.rs:295-340` (`pow10`, `round_divide`).

**Erwartete Wirkung:** Weniger Allokationen je Division und Quantisierung;
ob das die Laufzeit messbar senkt, entscheidet die Messung.

**Aufwand:** mittel
**Risiko:** mittel

**Messkriterium:** Zuerst messen: Benchmark für `div` und `quantize` sowie
Allokationszähler. Nach der Änderung dieselbe Messung; die Dezimal- und
Arithmetik-Tests bleiben unverändert grün.

**Status:** `vorgeschlagen` (Messung zuerst)

## H-FE-1 Synchroner calculate-Pfad

**Kandidat:** `calculate_inner` führt Token-Austausch, SOAP-Aufruf und das
Warten auf das MQ-Ergebnis (`XREAD ... BLOCK 5000`) in einer Anfrage aus.
Prüfen, ob Warten und Arbeit entkoppelt werden können (zum Beispiel den
Worker während des Wartens freigeben), ohne die HTTP-Schnittstelle zu
ändern.

**Beleg:** `services/frontend/src/api.rs:441-640`.

**Erwartete Wirkung:** Kürzere Belegung je Anfrage und höhere
Nebenläufigkeit, sofern die Messung die Wartezeit als dominierenden Anteil
zeigt.

**Aufwand:** hoch
**Risiko:** mittel

**Messkriterium:** Zuerst messen: Anfragedauer und belegte Nebenläufigkeit
unter Last. Nach der Änderung dieselbe Messung; Erfolg nur, wenn Durchsatz
oder Latenz besser werden, ohne das Antwortformat zu ändern.

**Status:** `vorgeschlagen` (Messung zuerst)

## Zurückgestellte Kandidaten

Diese Kandidaten sind keine Vorschläge im obigen Sinn: Sie bleiben ohne
Bewertung von Aufwand, Risiko und Messkriterium, bis ein eigener Task sie
untersucht. Die Gründe stammen aus den Analysen `TASK-58.1.1` und
`TASK-58.1.2`.

| Kandidat | Grund | Status |
| --- | --- | --- |
| R-05 | Vor TASK-88 stand `65536` an mehreren Stellen für unterschiedliche Grenzen: SOAP-Request-Limit (`crates/calc-core/src/soap.rs:15`), Antwort-/Fehler-Body-Cap im inzwischen entfernten Frontend-SOAP-Client sowie Fehlertext-Limit (`services/frontend/src/api.rs:53`). Diese frühere Grenze beschreibt nicht mehr den aktiven Frontend-Aufrufpfad; das SOAP-Request-Limit bleibt für den Backend-SOAP-Endpunkt relevant. | `zurueckgestellt` |
| R-06 | Config-Loader-Muster sind ähnlich, aber nicht identisch (`services/frontend/src/config.rs:33-122`, `services/backend/src/config.rs:69-227`); ein Zusammenführen lohnt nur bei einem echt gemeinsamen Helfer. | `zurueckgestellt` |
| WebUI-JS-Validierung | Cross-Language-Duplikat zwischen Rust und JavaScript; nur über Wasm oder Codegen sinnvoll zu vereinheitlichen. | `zurueckgestellt` |
| H-CORE-2 | SOAP-String-Kopien, durch 64 KiB begrenzt; nur nach Profil untersuchen. | `zurueckgestellt` |
| H-FE-2 | HashMap-Allokation je Poll; nur nach Profil untersuchen. | `zurueckgestellt` |
| H-FE-3 | SOAP-Envelope-Allokation je Submit; nur nach Profil untersuchen. | `zurueckgestellt` |
