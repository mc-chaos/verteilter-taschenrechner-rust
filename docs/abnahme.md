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
  `0.1.0`. Es existiert noch kein Tag `vX.Y.Z`.
- Das Repository hat kein Remote. Der GitHub-Actions-Workflow
  in `.github/workflows/ci.yml` ist eine inaktive Vorbereitung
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

- [ ] `git rev-parse HEAD` zeigt den aktuellen `main`-Stand
  einschließlich `bc7d218` und der M10-Vorbereitung.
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
  (Baseline 22 Befunde, Obergrenze) und
  `python3 scripts/check-relative-links.py` mit `0`.

### 2. Stack starten und Health prüfen

- [ ] `scripts/stack-up.sh` startet den Stack und endet
  mit `0`. Fehlt `config/local-secrets.conf`, erzeugt
  `scripts/stack-up.sh --init-local-secrets` zufällige
  lokale Werte mit `chmod 600`.
- [ ] Der Aufruf der Health-Antwort der WebUI (Port
  `WEBUI_PORT` aus `config/local-secrets.conf`, Standard
  `8080`, siehe [README.md](../README.md#nutzung)) zeigt:

  ```bash
  curl -s http://localhost:8080/api/health
  ```

  Erwartet werden u. a. `status` mit Wert `ok`,
  `collector_healthy` mit Wert `true`,
  `accepted_spans > 0` und `failed_spans == 0`.

### 3. Fachliche Prüfung in der WebUI

- [ ] `0.1 + 0.2` wird über die WebUI als `0.3`
  angezeigt (dezimalgenau, siehe
  [PROJECT.md](PROJECT.md#erfolgskriterien)).
- [ ] Die übrigen Operatoren `-`, `*` und `/` liefern
  korrekte Ergebnisse; die Division rundet auf zehn
  Nachkommastellen.
- [ ] Nach mehr als zehn Berechnungen zeigt die Verlauf-
  Liste genau die zehn neuesten Einträge.
- [ ] Für denselben Eintrag stimmen Operanden, Operator,
  Ergebnis und Zeitstempel in Ergebnisantwort und Verlauf
  überein.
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

Zusätzlich entscheidet ein Mensch, ob für den abgenommenen
Stand ein Tag `v0.1.0` gesetzt wird (Versionsquelle:
`Cargo.toml`). Autonom wurde kein Tag angelegt.

## Nach der Abnahme

- [ ] Entscheidung und Name/Datum stehen in `TASK-11`.
- [ ] `M10` in [PROJECT.md](PROJECT.md#milestones) ist auf
  `abgeschlossen` gesetzt, und die Entscheidung ist
  dokumentiert.
- [ ] Der Stack ist bei Bedarf mit `scripts/stack-down.sh`
  heruntergefahren.
