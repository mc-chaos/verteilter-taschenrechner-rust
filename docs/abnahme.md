# Abnahme M10: Checkliste für einen Menschen

[README.md](../README.md) → [docs/index.md](index.md) →
**abnahme.md**

Diese Datei bereitet die Abnahme des Gesamtprojekts vor
(Milestone `M10`, Task `TASK-11`). Sie enthält die Prüfschritte
und die Vorlage für die Entscheidung. Die Abnahme selbst ist
ein menschlicher Schritt: Sie wird hier **nicht** entschieden,
kein Gate-Votum ersetzt sie, und der Status von `TASK-11`
wurde dafür nicht gesetzt.

TASK-11 enthält keine eigenen Abnahmekriterien. Die Prüfpunkte
unten leiten sich daher aus den Erfolgskriterien in
[PROJECT.md](PROJECT.md#erfolgskriterien), der Spezifikation
in [SPECS.md](SPECS.md) und der Teststrategie in
[testing.md](testing.md) ab.

## Ausgangslage (geprüft)

- Basis ist `bc7d218` („Merge branch 'M9/task-10'"). Die
  Milestone-Tasks `TASK-1` bis `TASK-10` (`M0` bis `M9`) stehen
  alle auf `Done`; nur `TASK-11` (`M10`) ist offen.
- Versionsquelle ist `Cargo.toml`, `[package].version`:
  `0.1.0`. Der Tag `v0.1.0` ist inzwischen gesetzt
  (Entscheidung `TASK-25`); die menschliche Abnahme
  selbst steht weiter aus (siehe „Entscheidung
  festhalten“ unten und F-46 in [findings.md](findings.md)).
- Zum damaligen Prüfstand war der GitHub-Actions-Workflow
  in `.github/workflows/ci.yml` eine inaktive Vorbereitung.
  Inzwischen liegt das Repository auf GitHub (Remote
  `upstream`); der Workflow läuft bei Push und Pull Request
  (Details: [quality.md](quality.md#github-ci)).

Autonom vorbereitet wurden diese Checkliste, der Endstand der
Milestone-Tabelle in [PROJECT.md](PROJECT.md#milestones)
(`M8` und `M9` auf `abgeschlossen`, `M10` auf `aktiv`) sowie
der Eintrag in [CHANGELOG.md](../CHANGELOG.md). `M10` wird erst
nach der menschlichen Entscheidung auf `abgeschlossen`
gesetzt; maßgeblich bleibt der Status von `TASK-11` in
`backlog/`.

## Voraussetzungen

- Geprüft wird der aktuelle `main`-Stand nach dem Merge
  dieser Vorbereitung, nicht dieser Worktree.
- Rootless Podman mit `podman-compose`, Bash 4+, Git und die
  `backlog`-CLI stehen bereit
  (siehe [README.md](../README.md#voraussetzungen)).
- Für Schritt 1 liegen `shellcheck`, `yamllint`, `bats`,
  `markdownlint` und `python3` im `PATH`, und die Git-Hooks
  sind installiert (`bash .githooks/autohook.sh install`);
  ohne installierte Hooks schlägt `scripts/doctor.sh` fehl.
  Für die Bats-Tests ist zusätzlich PyYAML nötig
  (Paket `python3-yaml`, Python-Import `yaml`): Mehrere
  Tests unter `tests/unit/` werten YAML-Dateien damit aus
  (etwa über `tests/unit/compose_helpers.bash`); ohne
  PyYAML schlägt `bats tests/unit` fehl.
- Für Schritt 4 stehen Node.js/`npm` auf dem Host bereit;
  `scripts/run-e2e.sh` installiert bei Bedarf die
  Playwright-Abhängigkeiten und lädt Chromium herunter
  (Netzzugang nötig) und braucht `flock` und `curl`.
  `scripts/stack-up.sh` braucht ebenfalls `curl` für die
  Health-Wartezeit.
- Die lokale Konfiguration liegt als
  `config/local-secrets.conf` vor (abgeleitet aus
  `config/env-template`, nie versioniert) oder wird beim
  Stack-Start mit `--init-local-secrets` lokal erzeugt.
- Rust läuft ausschließlich im Container über
  `scripts/cargo.sh`; auf dem Host wird nichts installiert.

## Checkliste

Jeder Schritt ist mit Befehl beziehungsweise Beobachtung und
erwartetem Ergebnis angegeben. Ein Schritt gilt erst als
erfüllt, wenn sein erwartetes Ergebnis tatsächlich gesehen
wurde — nicht nur, weil der Befehl ohne Ausgabe endete.

### 1. Basis und Pflichtprüfungen

- [ ] `git merge-base --is-ancestor bc7d218 HEAD` endet
  mit `0`: `HEAD` stammt von `bc7d218` ab und enthält die
  M10-Vorbereitung. (`git log --oneline` zeigt dieselbe
  Abstammung.)
- [ ] Alle Pflichtbefehle aus [quality.md](quality.md)
  enden mit Exit-Code `0`:

  ```bash
  scripts/cargo.sh fmt --all -- --check
  scripts/cargo.sh clippy --workspace --all-targets -- -D warnings
  scripts/cargo.sh test --workspace
  scripts/cargo.sh test --manifest-path tests/Cargo.toml
  shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*
  yamllint .
  bats tests/unit
  scripts/doctor.sh
  ```

- [ ] `scripts/check-markdownlint.sh` endet mit `0`
  (Baseline `0` im Skript, Ist-Befund 0;
  siehe [quality.md](quality.md#markdownlint-baseline-0-im-skript-ist-0))
  und `python3 scripts/check-relative-links.py` mit `0`.

### 2. Stack starten und Health prüfen

- [ ] `scripts/stack-up.sh` startet den Stack und endet
  mit `0`. Fehlt `config/local-secrets.conf`, erzeugt
  `scripts/stack-up.sh --init-local-secrets` zufällige
  lokale Werte mit `chmod 600`.
- [ ] Port und Health-Antwort werden so ermittelt, wie es
  `scripts/run-e2e.sh` tut: Der `WEBUI_PORT` steht in
  `config/local-secrets.conf` (Standard `8080`, siehe
  [README.md](../README.md#nutzung)):

  ```bash
  webui_port="$(sed -n 's/^WEBUI_PORT=//p' \
    config/local-secrets.conf | tail -n 1)"
  webui_port="${webui_port:-8080}"
  curl -s "http://localhost:${webui_port}/api/health"
  ```

  Direkt nach dem Start ist nur die Readiness der
  Basisdienste zu erwarten: HTTP `200` mit `db` und `mq`
  jeweils `ok`. `scripts/stack-up.sh` wartet nur auf
  HTTP `200`, nicht auf den Collector; `status` kann
  noch `degraded` lauten.
- [ ] Anschließend wie in `scripts/run-e2e.sh` explizit
  warten, bis dieselbe Health-Antwort
  `"collector_healthy":true` und `status` mit Wert `ok`
  zeigt. `accepted_spans > 0` wird hier noch **nicht**
  verlangt: Der Zähler steigt nur bei Exporten, die das
  HTTP-OTLP-Gateway des Frontend mit `2xx` annimmt.
  Nginx exportiert seine Spans per gRPC direkt an das
  Frontend. Der Browser exportiert seine Spans
  fire-and-forget im Anschluss an jeden seiner Requests
  (also auch schon nach dem Laden des Verlaufs beim
  Seitenaufbau) und spätestens nach der ersten
  Berechnungsinteraktion in Schritt 3 — ein einmaliges
  sofortiges Abfragen nach der Interaktion kann den
  noch nicht exportierten Stand zeigen. Der Zähler wird
  daher erst in Schritt 3 mit Wartezeit geprüft.

### 3. Fachliche Prüfung in der WebUI

- [ ] `0.1 + 0.2` wird über die WebUI als `0.3`
  angezeigt (dezimalgenau, siehe
  [PROJECT.md](PROJECT.md#erfolgskriterien)).
- [ ] Die übrigen Operatoren `-`, `*` und `/` liefern
  korrekte Ergebnisse; die Division rundet auf zehn
  Nachkommastellen.
- [ ] Nach mehr als zehn Berechnungen zeigt die Verlauf-
  Liste genau die zehn neuesten Einträge.
- [ ] Für denselben Eintrag ist die Übereinstimmung
  geprüft. Die Ergebnisfläche der WebUI zeigt nur das
  Ergebnis; die Verlaufszeile zeigt Zeitstempel,
  Ausdruck (Operanden und Operator) und Ergebnis. Zum
  Abgleich der vollständigen Felder (`operand_a`,
  `operator`, `operand_b`, `result`, `created_at`) die
  Antwort von `POST /api/calculate` (Browser-Devtools,
  Tab „Netzwerk“) mit dem Eintrag derselben
  `calculation_id` aus `GET /api/history` vergleichen.
- [ ] Nach der ersten Berechnung in der WebUI zeigt die
  Health-Antwort aus Schritt 2 nun `accepted_spans > 0`
  bei `failed_spans == 0`, weil der Browser seine Spans
  per HTTP-OTLP an das Frontend-Gateway exportiert hat.
  Dafür die Health-Antwort wiederholt abfragen
  (Polling, etwa bis zu 15 s wie im E2E-Test gegen
  `accepted_spans`-Zuwachs), bis der Zähler gestiegen
  ist — nicht nur einmalig sofort nach der Interaktion
  prüfen.
- [x] TraceID in der Otel-TUI prüfen (AC7 aus `TASK-11`,
  Aufgabe in `TASK-11.7`): In der Otel-TUI erscheint je
  Berechnung aus Schritt 3 genau ein Trace; die TraceID
  desselben Laufs ist über Browser, Nginx, Frontend,
  Backend, DB und MQ durchgängig dieselbe (siehe
  [observability.md](observability.md)). Von der geprüften
  Trace-Ansicht einen Screenshot als Nachweis in
  `TASK-11.7` festhalten; eine neue Berechnung beginnt mit
  einer neuen, global ausgetauschten TraceID.
- [ ] Division durch Null wird in der WebUI gesperrt und
  erzeugt keinen Verlaufseintrag.
- [ ] Nur die WebUI veröffentlicht einen Host-Port
  (Loopback, Standard `8080`); Frontend, Backend,
  PostgreSQL, Redis und Collector bleiben ohne Host-Port
  (siehe [SPECS.md](SPECS.md#6-container-topologie-und-härtung)).

### 4. End-to-End-Lauf

- [ ] `scripts/run-e2e.sh` endet mit Exit-Code `0`. Das
  Skript baut den Stack auf, wartet auf Health- und
  Collector-Bereitschaft, führt die Playwright-Suite aus
  und baut den Stack danach wieder ab (mit `--keep-up`
  bleibt er zur Fehlersuche stehen).
- [ ] Die Suite bestätigt dabei den Lauf über die
  nutzerseitige Oberfläche, die Historie mit genau zehn
  Einträgen und die OTel-Zähler ohne fehlgeschlagene
  Span-Exporte (Details: [testing.md](testing.md)).

### 5. Dokumentationsstand

- [ ] [docs/index.md](index.md) erreicht alle Themen-
  dokumente, und keine relative Verlinkung ist gebrochen
  (siehe Schritt 1).
- [ ] [PROJECT.md](PROJECT.md#milestones) zeigt `M0` bis
  `M9` als `abgeschlossen` und `M10` als `aktiv`.
- [ ] [CHANGELOG.md](../CHANGELOG.md) führt die Änderungen
  seit der letzten Version unter `[Unreleased]`.

## Entscheidung festhalten (nur durch einen Menschen)

Diese Vorbereitung trifft keine der folgenden Entscheidungen.
Der Mensch füllt die Tabelle aus; erst danach wird die
Entscheidung in `TASK-11` vermerkt und der Task-Status von
der zuständigen Lane gesetzt.

| Ergebnis | Name | Datum | Anmerkungen und Funde |
|---|---|---|---|
| abgenommen / mit Auflagen / nicht abgenommen | | | |

Offene Punkte und Funde werden als eigene Spaltennotiz oder
im Task benannt, nicht stillschweigend übergangen. Werden
Auflagen festgestellt, bleibt `M10` offen, bis sie erfüllt
sind.

Zusätzlich hat ein Mensch entschieden: Für den
abgenommenen Stand wird ein Tag `v0.1.0` gesetzt
(Versionsquelle: `Cargo.toml`, Entscheidung
`TASK-25`). Der Tag `v0.1.0` ist inzwischen auf
`main` gesetzt; die menschliche Abnahme ist erfolgt
(Sascha, 14-12-2026; eingetragen in `TASK-11`).

## Nach der Abnahme

- [x] Entscheidung und Name/Datum stehen in `TASK-11`.
- [x] `M10` in [PROJECT.md](PROJECT.md#milestones) ist auf
  `abgeschlossen` gesetzt, und die Entscheidung ist
  dokumentiert.
- [x] Der Release-Tag `v0.1.0` ist bereits auf `main`
  gesetzt (Commit `b153b25`, Entscheidung `TASK-25`). Die
  menschliche Abnahme steht damit weiter aus und wird durch
  den gesetzten Tag nicht ersetzt.
- [x] Der Stack ist bei Bedarf mit `scripts/stack-down.sh`
  heruntergefahren.
