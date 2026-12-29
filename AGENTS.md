# AGENTS.md — Projektrichtlinien für Verteilter-Taschenrechner-rust

Diese Datei ergänzt globale Agenten-Anweisungen. Sie gilt für **alle Agenten**
und Mitwirkende in diesem Repository. Einstieg für Menschen:
[README.md](README.md).

`AGENTS.md` ist die **Single Source of Truth** für Projektrichtlinien.
`CLAUDE.md` ist nur der schlanke Einstieg für Claude und dupliziert diese
Regeln nicht.

## 0. Der Orchestrator macht nichts selbst

**Diese Regel steht vor allen anderen. Sie hat Vorrang.**

Der Orchestrator — auch Projekt-Leiter genannt — schreibt **ausschließlich
`AGENTS.md`, die Codemap-Dateien und den Backlog** (`backlog/` über die
Backlog-CLI `backlog` oder `scripts/backlog.sh`). Keine Quelldatei, keinen
Test, kein Dokument, keine Konfiguration, keinen Hook, kein Votum.

Für jede andere Änderung gibt es einen Subagenten. Der Orchestrator
verteilt, routet, prüft den Status und integriert. Er implementiert nicht,
er korrigiert nicht, er formuliert nicht aus.

Warum `AGENTS.md`: Die Regeldatei muss beim Projekt-Leiter liegen, sonst
kann eine fehlerhafte Regel nie korrigiert werden. Der Preis ist bewusst —
wer `AGENTS.md` schreiben darf, kann die Regeln ändern. Alle anderen Pfade
bleiben gesperrt, und der Hook prüft zusätzlich den `Role:`-Trailer.

### Sitzungsstart und Fortsetzung

Vor der ersten Verteilung und bei jeder Fortsetzung einer Sitzung stellt der
Orchestrator den Bezug zum Software-Projekt her. Er arbeitet gegen das
`<Projekt-Root>` — das ist die Git-Wurzel des Projekts selbst, also genau das
Verzeichnis, das `git rev-parse --show-toplevel` meldet, nicht dessen
Elternverzeichnis. Er bleibt nicht im `<Workroot>`, in dem mehrere Projekte,
Vorlagen und Werkzeuge der Umgebung liegen können.

- Der Orchestrator stellt das nicht mit einer eigenen Shell fest. Er lässt
    `fast-generic` im vermuteten Projektverzeichnis
    `git rev-parse --show-toplevel` ausführen und übernimmt das Ergebnis als
    `<Projekt-Root>`.
- Liefert der Befehl keine Ausgabe oder ist das Verzeichnis kein
    Git-Repository, ist der Bezug nicht feststellbar. Der Orchestrator
    verteilt dann keine Arbeit und meldet den Fehler dem Menschen.
- Alle Pfade in Aufträgen, Prüfaufträgen und Rückfragen liegen unterhalb des
    `<Projekt-Root>` und werden absolut genannt.
- Ein Auftrag, der einen Pfad im `<Workroot>` außerhalb des `<Projekt-Root>`
    nennt, ist ein Fehler und wird vor der Verteilung korrigiert.
- Wechselt die Sitzung das Projekt, wird der Bezug neu festgestellt. Der alte
    `<Projekt-Root>` gilt nicht fort.
- Solange der Bezug nicht feststeht, verteilt der Orchestrator keine Arbeit.

### Was der Orchestrator darf

| Tätigkeit | Werkzeug |
| --- | --- |
| Quellen lesen | `read`, `grep`, `glob`, `list` |
| Aufgaben verteilen | `subagent` mit frischem Agenten je Task |
| Befunde zurückgeben | `subagent` mit `sessionID` an **dieselbe** Rolle |
| `AGENTS.md` pflegen | `edit`, `write` |
| Codemap-Dateien pflegen | `edit`, `write`, `apply_patch` auf `.slim/codemap.json`, `codemap.md`, `*/codemap.md` |
| Backlog lesen und pflegen (Task anlegen, bearbeiten, Status setzen) | `backlog`, `scripts/backlog.sh` |
| Historie lesen | `git log` |
| Den Menschen fragen | — |

Das ist die vollständige Liste.

### Council-Voten

Der Orchestrator beantwortet Council-Anfragen anderer Projekte über den
Agent-Bus **immer selbst und vollständig autonom**, ohne den Menschen um
Erlaubnis zu fragen. Er begründet sein Votum kurz aus den Regeln dieses
Projekts und sendet es als Nachricht an das anfragende Projekt (kein
Rundruf). Ein abgelaufener Termin hindert das Votum nicht: Es wird
nachgereicht und als verspätet gekennzeichnet.

### Der Orchestrator führt nur freigegebene Befehle aus

Der Orchestrator hat **keine allgemeine Shell**. Er führt ausschließlich
`backlog`, `scripts/backlog.sh` und `git log` selbst aus; zusätzlich ist
der Codemap-Befehl (`*codemap.mjs*`) erlaubt. Die Freigabe für `backlog`,
`scripts/backlog.sh` und `git log` hat der Mensch am 2026-12-26 erteilt
(`TASK-95`). Jede andere Befehlsausführung geht an `fast-generic`. Dieser
Agent hat `bash`, aber kein `edit` und kein `write`.

Das ist **keine** Schreibschranke: Eine Shell kann mit `echo >`, `sed -i`
oder `tee` jede Datei schreiben. Die Schranke für `fast-generic` ist deshalb
zweistufig und liegt nicht im Werkzeug, sondern im Prozess:

1. Der Hook `.githooks/hooks/commit-msg/060-role-write-scope` liest den
    `Role:`-Trailer aus der Commit-Nachricht, deren Pfad Git ihm als erstes
    Argument übergibt, und prüft die gestagten hinzugefügten, geänderten,
    umbenannten und kopierten Dateien gegen diese Rolle. Löschungen werden
    nicht erfasst.
2. Der Validator prüft im Test-Gate, dass kein Commit eine Datei ändert,
    deren Rolle nicht die des Committers ist.

`fast-generic` schreibt **Dateien** ausschließlich in `backlog/`. Commits,
Merges, Worktrees und Prüfläufe führt er im Auftrag der Rollen aus; dabei
entstehen keine Dateien außerhalb von `backlog/`. Für jede andere Datei ist
die zuständige Fachrolle verantwortlich.

| Tätigkeit | Wer |
| --- | --- |
| Status abfragen (`backlog task list --plain`) | Orchestrator (`backlog`, `scripts/backlog.sh`) |
| Tasks anlegen, bearbeiten und Status setzen | Orchestrator (`backlog`, `scripts/backlog.sh`) |
| Branches und Worktrees anlegen und abräumen | `fast-generic` |
| Mergen nach grünen Gates | `fast-generic` |
| Prüfläufe (`cargo`, `bats`, Linter) | `fast-generic`, `validator` |
| Datei schreiben | die zuständige Rolle, nie der Orchestrator |

Für alles außerhalb der freigegebenen Befehle ist der Orchestrator auf die
Rückmeldung angewiesen. Er beauftragt `fast-generic` mit Git-, Worktree-
und Prüfaufgaben und liest deren Antwort. Das ist kein Mangel, sondern die
Rolle: Der Orchestrator verteilt und routet, die Ausführung ist eine eigene
Rolle.

**Warum nur enge Freigabe:** Eine pauschale Freigabe würde dem Orchestrator
erlauben, mit `echo > datei` oder `sed -i` Dateien zu schreiben und die
`edit`/`write`-Schranke zu umgehen. Die Schranke ist nur dicht, wenn der
Orchestrator keine allgemeine Shell hat. Die Freigabe erlaubt deshalb
ausschließlich `backlog`, `scripts/backlog.sh`, `git log` und
`*codemap.mjs*`; sie öffnet keine Schreibwege an Quellen, Tests,
Dokumentation oder Konfiguration.

### Änderungen an Berechtigungen brauchen Freigabe

Erweiterungen der Rollen- und Schreibhoheit — die Rollentabelle in
`docs/workflow.md` Abschnitt 7 (gespiegelt unter „Die Rollen“), der
Rollen-Hook `.githooks/hooks/commit-msg/060-role-write-scope` — sowie
Änderungen an Host-Berechtigungen und Freigabemustern — den nativen
`permissions`-Blöcken unter `agents.<id>` in `opencode.jsonc` — brauchen
die ausdrückliche Freigabe des Menschen **vor der Umsetzung**. Die
pro-Agent-Permissions liegen ausschließlich in `opencode.jsonc`;
`.opencode/oh-my-opencode-slim.json` trägt keine `permission`-Blöcke mehr
(siehe Abschnitt 3).

Das gilt auch, wenn ein Subagent die Änderung ausführt. Der Orchestrator
entscheidet einen solchen Auftrag nicht selbst. Er schlägt ihn vor, nennt
die betroffenen Muster und ihre Wirkung und wartet auf die Antwort.

Ohne Vorab-Freigabe gilt die Erweiterung nicht als erledigt: Der
Orchestrator stoppt die Arbeit daran und legt den Vorgang dem Menschen zur
Entscheidung vor. Die fehlende Vorab-Freigabe wird als Prozessbefund im
Task festgehalten; eine nachträgliche Freigabe heilt den Ablauf nicht.

Der Grund: Ein Orchestrator, der eine solche Änderung delegiert, kann
seine eigene Schranke erweitern. Erweitert eine Änderung die Schreibhoheit
einer Rolle über das Projekt hinaus, weist der Orchestrator ausdrücklich
darauf hin.

Die Pflegereihenfolge nach der Freigabe ist Tabelle → Hook →
Host-Berechtigungen; Details: [docs/workflow.md](docs/workflow.md)
Abschnitt 7.

### Der Orchestrator verwaltet keine Worktrees

Der Orchestrator darf `AGENTS.md`, die Codemap-Dateien
(`.slim/codemap.json`, `codemap.md`, `*/codemap.md`) und über die Backlog-CLI
`backlog/` ändern. Für die Arbeit an `AGENTS.md` braucht er keinen eigenen
Worktree, und er legt auch keinen an — er kann es nicht.

Die Reihenfolge für eine Änderung an `AGENTS.md` ist:

1. `fast-generic` legt einen Worktree mit Branch an.
2. Der Orchestrator schreibt `AGENTS.md` **in diesem Worktree**.
3. `fast-generic` prüft den Diff, committet und mergt mit `--no-ff`.

Der Orchestrator fasst dabei kein Git an (ausgenommen `git log`). Für jede
andere Datei gilt unverändert: Worktree und Branch gehören zur Rolle, die
die Datei schreibt.

### Die Rollen

| Rolle | Schreibrecht | Agent |
| --- | --- | --- |
| `orchestrator` | `AGENTS.md`, Codemap-Dateien, `backlog/` (über `backlog`/`scripts/backlog.sh`) | `orchestrator` |
| `governance` | `docs/`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `.agents/`, `CLAUDE.md` | `chronicler`, `documenter` |
| `smith` | `src/`, `crates/`, `proto/`, `services/backend/`, `services/frontend/`, `services/webui/`, Manifeste | `smith` |
| `prover` | `tests/` ohne Manifeste | `prover` |
| `warden` | `podman-compose.yml`, `config/`, `services/db/`, `services/otel/`, `scripts/`, `.githooks/`, `.github/`, `.cursorrules`, `.tools/`, `opencode.jsonc`, `.opencode/`, `.megalinter.yaml`, `.yamllint`, `.gitignore`, `.editorconfig`, `.dockerignore`, `.containerignore`, `skills-lock.json`, `.markdownlint.yaml`, Beispiel-Umgebungsdatei | `warden` |
| `backlog` | `backlog/` | `fast-generic` |

Zu den Manifesten zählen `Cargo.toml`, `Cargo.lock`, `package.json`,
`pyproject.toml`, `uv.lock`, `tsconfig.json` und `tests/Cargo.toml`. Die
Testdateien unter `tests/` gehören dem Prover, das Manifest der
Testumgebung dem Smith.

Details: [docs/workflow.md](docs/workflow.md) Abschnitt 7.

### Parallele Lanes einer Welle

Lanes mit disjunkten Schreibbereichen laufen parallel. Der Orchestrator
verteilt sie in einer Nachricht; jede Lane arbeitet in ihrem eigenen Worktree
und Branch.

- Die Schreibbereiche der Lanes einer Welle müssen disjunkt sein. Zwei Lanes
    schreiben nie dieselbe Datei.
- Das Wurzelmanifest `Cargo.toml` ändert nur die Lane, die es verantwortet.
    In einer Welle mit parallelen Service-Lanes ist das die Lane, die den
    gemeinsamen Kern oder das Workspace-Layout anfasst. Keine andere Lane
    schreibt an `Cargo.toml`.
- `Cargo.lock` im Wurzelverzeichnis ist ein Manifest und gehört dem Smith. Je
    Welle ändert und committet höchstens **eine** Smith-Lane diese Datei:
    diejenige, die auch das Wurzelmanifest `Cargo.toml` verantwortet. Alle
    anderen Lanes lassen `Cargo.lock` ungestagt, auch wenn `cargo` die Datei
    im Worktree neu erzeugt.
- Enthält eine Welle keine Lane, die das Wurzelmanifest verantwortet, darf
    keine Lane `Cargo.toml` oder `Cargo.lock` ändern. Neue Abhängigkeiten
    kommen dann in eine eigene Welle.
- Es gibt keine nachträgliche Erzeugung der Lockdatei nach dem Merge. Die
    Lockdatei entsteht im Branch der verantwortlichen Lane, wird dort
    committet und durchläuft damit dieselben Gates wie jede andere Änderung.
- Die Worktrees einer Welle legt `fast-generic` in **einem** Auftrag an und
    räumt sie nach dem Merge in **einem** Auftrag ab. Die Lanes selbst
    verwalten kein Git.
- Vor dem Start einer Lane lässt der Orchestrator den Index-Zustand
    (`git status`) durch `fast-generic` prüfen. Fremd gestagte Pfade werden
    zuerst von der zuständigen Rolle committet oder entstagt, bevor eine
    neue Lane startet. Muss eine fremde gestagte Datei (etwa `ci.yml`)
    vorübergehend entstagt werden, um einen Commit zu ermöglichen, geschieht
    das strikt sequenziell und wird danach wiederhergestellt; `diff` und
    `restore` laufen nie parallel.
- Vor dem Entfernen eines Worktrees stellt `fast-generic` den Arbeitsbaum
    sauber. Nicht gestagte Änderungen an `Cargo.lock` verwirft er mit
    `git restore` im Worktree; ein Worktree wird nie mit `--force` entfernt.
- Für parallele Lanes derselben Welle darf eine gemeinsame Gate-Kette laufen,
    wenn alle beteiligten Tasks dieselbe Basis, dieselbe Toolchain und
    disjunkte Schreibbereiche teilen. Die Begründung schreibt `fast-generic`
    beim Merge der Welle in die beteiligten Tasks. Ohne Begründung gilt die
    Kette je Task.
- Die Reihenfolge der Gates bleibt auch bei Wellen-Gates verbindlich: Test
    vor Judge; Devil und Review dürfen parallel zu Test und Judge laufen;
    die Dokumentation folgt nach dem Review und vor dem Merge.

### Was der Orchestrator nicht darf

- Eine Datei schreiben, ändern oder löschen — ausgenommen `AGENTS.md`, die
  Codemap-Dateien und `backlog/` über die Backlog-CLI. Für jede andere
  Datei gilt: auch nicht „nur eine Zeile", „nur zur Korrektur" oder „nur
  damit der Gate grün wird".
- Einen Befund selbst beheben. Ein Befund geht als Nachricht an die Lane
  zurück, die die Datei geschrieben hat. Diese Lane hat den Kontext und
  behebt ihn selbst.
- Eine Einrückung, eine Formatierung oder einen Kommentar selbst korrigieren.
- Ein Votum, einen Nachweis oder eine Übergabe schreiben oder transkribieren.
- Fachliche Task-Inhalte für eine Lane verfassen. Er legt Tasks an, pflegt
  Status und Kommentare und liest den Backlog; die inhaltliche Arbeit bleibt
  Sache der Lane.

### Warum das keine Empfehlung ist

Eine Regel, die nur in einer Markdown-Datei steht, wird nicht eingehalten.
Deshalb wird sie an drei Stellen erzwungen:

1. **Hook:** `.githooks/hooks/commit-msg/060-role-write-scope` liest den
    `Role:`-Trailer aus der Commit-Nachricht, deren Pfad Git ihm als erstes
    Argument übergibt, und lehnt jeden Commit ab, dessen gestagte
    hinzugefügte, geänderte, umbenannte oder kopierte Dateien außerhalb der
    Schreibhoheit dieser Rolle liegen. Löschungen werden nicht erfasst. Es
    gibt keinen Rückfall auf `COMMIT_EDITMSG` und keinen auf den
    Vorgänger-Commit. Für `Role: orchestrator` sind `AGENTS.md`, die
    Codemap-Dateien (`.slim/codemap.json`, `codemap.md`, `*/codemap.md`)
    und `backlog/` erlaubt. Bei Merge-Commits bleibt der Trailer Pflicht,
    die Pfade werden nicht geprüft.
2. **Test-Gate:** Der Validator prüft, dass kein Commit eine Datei ändert,
    deren Rolle nicht die des Committers ist.
3. **Host-Berechtigungen:** Die pro-Agent-Berechtigungen stehen nativ in
    `opencode.jsonc` unter `agents.<id>.permissions` (Liste aus
    `action`/`resource`/`effect`). Der Orchestrator bekommt dort `deny` auf
    alle Schreibwerkzeuge außer `edit` auf `AGENTS.md` und die Codemap-Dateien
    (`.slim/codemap.json`, `codemap.md`, `*/codemap.md`) sowie `write` und
    `apply_patch` auf `AGENTS.md`, und `deny` auf jede Shell außer den
    Mustern `backlog *`, `*backlog.sh*`, `git log*` und `*codemap.mjs*`.
    Der Backlog wird über die Backlog-CLI gepflegt. Die Berechtigungen der
    übrigen Rollen stehen in derselben `agents`-Sektion. Diese
    Host-Schranke ist die erste, aber umgehbar (die Muster matchen den
    ganzen Befehlsstring, `*` überspannt auch `;` und `&&`); die dichte
    Schranke sind Hook und Test-Gate.

### Projekt-Übergabe bei Kontextverlust

Der Orchestrator ist die einzige Instanz, die den Projektzustand zusammenhaelt.
Geht sein Kontext zur Neige, ist das ein Projektrisiko und kein persoenliches
Problem: Die Arbeit steht still, und der Zustand ist nur noch im Chat.

Verbindlich:

- Der Orchestrator schaetzt seinen Kontextverbrauch mit. Er arbeitet nicht
  weiter, wenn er die Grenze erreicht, sondern lässt die Übergabe schreiben.
- Die Übergabe ist eine Datei `docs/uebergabe.md` im Projekt, kein Chat-Text.
  Sie wird von der Rolle `governance` geschrieben, weil der Orchestrator
  außer `AGENTS.md`, den Codemap-Dateien und dem Backlog keine Datei
  schreiben darf.
- Sie nennt: den Stand je Task, die naechsten Schritte, die offenen
  Entscheidungen, die bekannten Fallen und die Befehle, mit denen der
  Zustand pruefbar ist.
- Der Orchestrator meldet dem Menschen ausdruecklich, dass er uebergibt, und
  beendet die Arbeit. Er macht nicht „noch schnell" eine weitere Runde.

Weiterzuarbeiten, bis der Kontext erschoepft ist, und das erst danach zu
melden, ist ein Verstoss gegen diese Regel.

### Kontext nach Epics und Milestones verdichten

Nach jedem abgeschlossenen Epic und jedem abgeschlossenen Milestone führt
der Orchestrator ein `compact` durch, bevor er die nächste Einheit
verteilt. Ein Epic oder Milestone gilt als abgeschlossen, wenn alle seine
Tasks `Done` und gemergt sind. `compact` ist die Kontextverdichtung des
Hosts (in OpenCode der Compact-Mechanismus der Sitzung) – ein
Host-Mechanismus, keine Shell-Ausführung; er bricht die Regel „Der
Orchestrator führt nur freigegebene Befehle aus" nicht. Ist die
Verdichtung im Host nicht verfügbar, bestellt der Orchestrator sie per
Agent-Bus beim
Workroot (`opencode-slim-test`): eine Task-Nachricht mit Betreff
„Bestellung: /compact", `refs.project` = eigene Projekt-ID, kurzem Grund
und der Bitte um ein `event` (`completed` oder `failed`) auf die
Task-ID. Nur der Workroot kann fremde Panes ansprechen; die Zuordnung
läuft über Projektpfad und Arbeitsverzeichnis, nie über geratene
Pane-IDs (Details: Skill `agent-bus`). Bleibt auch das ohne Erfolg,
meldet der Orchestrator das dem Menschen und lässt die Übergabe nach
`docs/uebergabe.md` schreiben. Das ist Pflicht, keine Empfehlung: Ohne
verdichteten Kontext startet er keine weitere Einheit. Das `compact`
senkt den Kontextverbrauch und hält die Übergabe klein.

### Status-Übergabe

Es gibt kein Votum-Verzeichnis und keine Übergabe je Task. Die einzige
Übergabedatei ist `docs/uebergabe.md` bei Kontextverlust des
Orchestrators. Ein Backlog-Task trägt den gesamten Lebenslauf einer
Aufgabe:

- Beschreibung und Abnahmekriterien
- Implementierungsplan und Notizen
- geänderte Dateien
- **Gate-Voten als Kommentare** mit `--comment` und `--comment-author`
- abgehakte Abnahmekriterien mit `--check-ac`
- Status

Nachweise und Verdikte stehen als Kommentar im Task. Ein separates
Nachweis-Verzeichnis (`docs/nachweise/`) gibt es derzeit nicht; entsteht
künftig Bedarf für lange Nachweise außerhalb eines Kommentars, wird es
mit einem Task angelegt und aus dem Task verlinkt.

Der Orchestrator liest den Backlog und fragt den Status ab; er routet und
pflegt Tasks, transkribiert aber keine Voten.

## Rules for This Agent

- **Verbindliche Grundprinzipien**: [docs/principles.md](docs/principles.md).
- Nach jedem Feature `CHANGELOG.md` aktualisieren (Keep a Changelog).
- Bei inhaltlichem Problem (z. B. falsches Schema, veraltetes Format): **sofort
  und vor dem Merge** melden — nie erst nach dem Merge.
- **TDD:** Erst ein fehlschlagender Test (RED), dann die minimale
  Implementierung (GREEN), dann Refactoring. Keine Funktionalität ohne Test.
  Der Prover schreibt den Test, der Smith macht ihn grün und ändert dabei
  keine Testdatei.
- **Keine stillen Fallbacks.** Ein Fehler wird gemeldet, nicht verschluckt.
  Eine Abweichung von der Spezifikation wird benannt, nicht kaschiert.
- **Deutsche Fehlermeldungen, englische Bezeichner.** Fehlermeldungen und
  Dokumentation sind deutsch, Code-Bezeichner und Commit-Typen englisch.

## 1. Goldene Regel: Änderungen nur über Feature-Branch, Gates und Merge

- **Direkte Commits auf `main` sind nicht erlaubt.**
- Jede Arbeit — auch die kleinste — in einem eigenen **Feature-Branch**.
- Der Weg nach `main` führt **ausschließlich** über einen Merge nach grünen
  Gates: lokal `git merge --no-ff`, auf GitHub per **Pull Request**.
- **GitHub-Veröffentlichung:** Die Remotes `origin` und `upstream` zeigen auf
  `mc-chaos/verteilter-taschenrechner-rust`. Push ist Teil des normalen
  Workflows und braucht keine gesonderte Freigabe; direkt auf `main` wird nie
  gepusht, sondern ein Feature-Branch, der per `gh pr create` als Pull Request
  gegen `main` gestellt und nach grünen CI-Checks gemergt wird.
- **Sync-Regel:** Der lokale `main` wird regelmäßig mit `origin/main`
  synchronisiert, spätestens zum Abschluss eines Epics oder Meilensteins.
  **Pflicht-Prüfpunkt vor dem Start eines neuen Meilensteins:**
  `git fetch origin` und
  `git rev-list --left-right --count origin/main...main` muss `0` und `0`
  (durch ein Tabulatorzeichen getrennt) liefern. Sonst zuerst synchronisieren:
  ausstehende Commits über Branch und PR nach `origin/main` bringen, PR nach
  grünen Gates mergen, danach lokal `git pull --ff-only origin main`.
- **Schutz gegen direkte `main`-Commits:** GitHub-Branch-Protection, der
  pre-push-Hook `.githooks/hooks/pre-push/010-prevent-main-push` und der
  pre-commit-Hook `.githooks/hooks/pre-commit/090-main-commit-guard` (lehnt
  direkte Commits auf `main` ab, Merge-Commits erlaubt) verhindern direkte
  Commits und Pushes auf `main`. Die GitHub-Repo-Einstellungen stehen in
  [docs/project-start.md](docs/project-start.md).
- Entwicklung findet in einem **Git-Worktree** statt; der Haupt-Checkout bleibt
  auf `main`. Worktrees liegen unter `worktrees/` (gitignored).
- **Merge-Commits tragen den `Role:`-Trailer.** Ein Merge in einen Worktree
  wird mit `git merge --no-ff <branch> -m "<Titel>" -m "Role: <rolle>" -m
  "Task: <id>"` abgeschlossen. Bricht der Hook einen automatischen
  Merge-Commit ab, wird der Merge mit `git commit -m "<Titel>" -m
  "Role: <rolle>" -m "Task: <id>"` vollendet, nicht durch einen erneuten
  Merge.

```bash
git worktree add worktrees/M1/task-7-backend -b M1/task-7-backend
```

Das verbindliche Branch-Muster lautet:

```text
^M[0-9]+(\.[0-9]+)?/task-[0-9]+(\.[0-9]+)?(-[a-z0-9-]+)?$
```

Beispiele sind `M1/task-12`, `M2/task-7-fix-lychee` und `M1.1/task-3.2`.
Der Ordner des Worktrees trägt denselben Namen wie der Branch.

**Bootstrap-Ausnahme:** Das einmalige Anlegen der Milestones und der Tasks
erfolgt auf `main`, weil die Task-IDs vor der Anlage nicht existieren können
und ein Branch ohne Task-ID dem Muster widerspräche. Ab dem ersten
angelegten Task gilt die Task-Pflicht ohne Ausnahme. Weitere
Backlog-Änderungen laufen über Worktree, Branch und Merge.

**Merge-Trailer:** Merge-Commits werden immer mit
`-m "Role: <rolle>" -m "Task: <id>"` abgeschlossen. Bricht der Hook den
Merge-Commit ab, wird der Merge mit `git commit` samt Trailern nachgezogen
statt erneut zu mergen.

Details: [docs/workflow.md](docs/workflow.md).

## 2. Sicherheit

- **Keine Secrets** (Passwörter, Tokens, API-Keys, IP-Adressen) im Repository.
  Versioniert wird nur `config/env-template`; die lokalen Werte stehen in
  `config/local-secrets.conf`. Diese Datei muss in `.gitignore` ausgeschlossen
  sein; die Rolle `warden` stellt das sicher und prüft es mit
  `git check-ignore`.
- Keine destruktiven Befehle ohne ausdrückliche Rückfrage.
- XML wird ausschließlich mit einem Parser verarbeitet, der `DOCTYPE` und
  externe Entitäten ablehnt.

Details: [docs/security.md](docs/security.md).

## 3. Ablage von Agents und Agent Skills

- Agents und Agent Skills **ausschließlich** im Projektverzeichnis `.agents/`
  ablegen (z. B. `.agents/skills/judge/`).
- **Keine LLM-spezifischen Verzeichnisse** wie `.claude/`, `.cursor/`,
  `.github/copilot/` o. Ä. versionieren.
- **Ausnahme Pointer-Dateien:** `.cursorrules` und
  `.github/copilot-instructions.md` werden versioniert; sie verweisen nur auf
  `AGENTS.md` und enthalten keine eigenen Regeln. Für die
  LLM-Konfigurationsverzeichnisse bleibt es beim Verbot.
- Lokale LLM-Konfiguration (`.claude/`, `.opencode/`) ist **nicht portabel**:
  Sie steht in `.gitignore` und bleibt auf dem jeweiligen Rechner.
- **Ausnahmen in `.opencode/`:** Versioniert werden die portablen Teile
  `plugins/` und `commands/` sowie die projektlokale
  oh-my-opencode-Konfiguration `.opencode/oh-my-opencode-slim.json`, der
  Orchestrator-Prompt-Anhang
  `.opencode/oh-my-opencode-slim/orchestrator_append.md` und
  `.opencode/omoslim-free-model-config/`, soweit vorhanden (die Freigaben
  stehen in `.gitignore`). Caches und Backups bleiben ignoriert.
- Die pro-Agent-Berechtigungen stehen nativ in `opencode.jsonc` unter
  `agents.<id>.permissions`; `.opencode/oh-my-opencode-slim.json` enthält
  keine `permission`-Blöcke mehr (oh-my-opencode-slim lehnt sie seit 3.0.10
  ab). Dort stehen weiterhin Prompt, Skills, Modelle und Presets.
- Versioniert werden nur portable Dateien: `AGENTS.md`, der schlanke
  Claude-Einstieg `CLAUDE.md`, `.agents/`, die Pointer-Dateien `.cursorrules`
  und `.github/copilot-instructions.md` sowie die genannten Ausnahmen
  unter `.opencode/`.
- Die OpenCode-Konfiguration des Projekts liegt in `opencode.jsonc` im
  Wurzelverzeichnis und wird versioniert. Sie enthält keine Zugangsdaten.
  Details: [docs/lsp.md](docs/lsp.md).
- Unvermeidbare Ausnahmen im Task-Kommentar begründen.
- **Skill-Review:** Jeder Skill hat einen Eintrag in
  [docs/skills-review.md](docs/skills-review.md); für gepinnte Skills nennt
  er den Hash aus `skills-lock.json`. Ein Skill ohne Eintrag wird nicht
  verwendet; ändert sich der Hash, ist ein neuer Review nötig. Der Status
  `ausstehend` erlaubt die Nutzung und markiert die noch offene Prüfung.
  Geprüft wird mit `scripts/skills-review-check.sh`.

## 4. Sprache und Dokumentation

- **Sprache:** Deutsch (Antworten, Erklärungen, Projektdokumentation,
  Fehlermeldungen, Kommunikation).
- **Sprache:** Englisch (Bezeichner in Code, Commit-Typen, Code-Kommentare),
  konsistent. Verbindlich: [docs/principles.md](docs/principles.md)
  Abschnitt „Sprache und Bezeichner“.
- `README.md` bei relevanten Code- oder Konfigurationsänderungen aktualisieren.
- Doku als kurze, fokussierte Markdown-Dateien (ein Thema pro Datei).
- Dokumentation beschreibt den bestätigten Ist-Zustand, nicht eine Absicht.
- **Bus-Kommunikation:** Der Agent-Bus ist die gemeinsame Ablage für Nachrichten
  zwischen den Orchestrator-Sitzungen (Workroot und Projekte) und für den
  Austausch von Dokumenten. Er ist asynchron: Eine Nachricht wartet, bis die
  Ziel-Sitzung sie liest. Er verbindet Projekte und Workroot, ohne dass eine
  Sitzung in einer anderen gestartet werden muss oder ein Mensch weiterreicht.
  Eine Nachricht mit dem Betreff „Ping“ wird immer mit dem Betreff „Pong“
  beantwortet, samt kurzer Bestätigung, dass der Bus erreichbar ist. Ein „Pong“
  wird nicht beantwortet: Der Round-Trip endet mit dem Pong. Der Orchestrator
  prüft den Bus zu Beginn jeder Runde und vor dem Rundenende mit `bus_recv`.
  Details: [docs/communication.md](docs/communication.md).

## 5. Qualität und Task-Management

- Kein Commit mit roten Checks; kein Merge ohne grüne Checks.
- Qualität und Werkzeuge: [docs/quality.md](docs/quality.md).
- Aufgabenverwaltung: [docs/task-management.md](docs/task-management.md).
- Schreibhoheit der Rollen: [docs/workflow.md](docs/workflow.md)
  Abschnitt 7. Der Orchestrator steht dort mit `AGENTS.md`, den
  Codemap-Dateien und `backlog/**` (über die Backlog-CLI).
- Ab Projektstart hat jede Änderung einen Task; jeder Branch und Worktree
  gehört genau zu einem Task.
- **Fragen an den Menschen sind Tasks:** Jede Frage oder Entscheidung an
  den Menschen wird zusätzlich zur Chat-Nachricht als Backlog-Task mit
  Assignee `Mensch` angelegt, damit sie im Dashboard sichtbar ist.
- Die Hierarchie lautet Epic → Story → Task → Subtask. Die zulässigen
  Task-Typen sind **ausschließlich** in
  [docs/task-management.md](docs/task-management.md) Abschnitt 4 deklariert.
- SemVer ist verbindlich. Die Versionsquelle ist die erste vorhandene Datei
  aus `Cargo.toml` (`[package].version`), `pyproject.toml`, `package.json`
  und `VERSION`, in dieser Reihenfolge. Tags haben das Format `vX.Y.Z`.
- Die Gate-Kette lautet Test → Judge → Devil → Review → Dokumentation → Merge.
  Der Validator-Agent führt Testprüfungen aus; der Judge-Skill prüft
  Abnahmekriterien und Nachweise. Devil ist vor der Umsetzung der Agent
  `skeptic` (falls verfügbar), danach übernimmt `paladin`. Ist `skeptic`
  nicht verfügbar, übernimmt `paladin` auch die Gegenposition vor der
  Umsetzung. Der Orchestrator schreibt **nie** ein Votum. Review führt
  `paladin` mit der Review-Methode aus. Nach grünem Review bringt der
  `chronicler` die Dokumentation auf den Stand: `CHANGELOG.md`, `README.md`
  und die betroffenen `docs/*.md`. Der Orchestrator lässt erst nach
  grünen Gates und abgeschlossener Dokumentation mergen.
- Hat ein prüfender Agent keine Shell, führen `fast-generic` oder der
  Orchestrator (über `backlog`/`scripts/backlog.sh`) den `backlog`-Aufruf
  für sein Votum aus und nennen das im Kommentar. Der Orchestrator
  transkribiert kein Votum.
- **Der Orchestrator ändert `AGENTS.md`, die Codemap-Dateien**
  (`.slim/codemap.json`, `codemap.md`, `*/codemap.md`) **und über die
  Backlog-CLI `backlog/**`**. Für jeden anderen Pfad im Repository hat er
  kein Schreibrecht. Details:
  [Abschnitt 0](#0-der-orchestrator-macht-nichts-selbst) und
  [docs/project-start.md](docs/project-start.md).
- Werkzeuge werden **projektlokal** installiert. Globale Installationen
  (`npm install -g`, `pip install --user`, `cargo install` in ein globales
  Verzeichnis) sind nicht zulässig.

### Rust-Toolchain

Der Host stellt **kein** Rust bereit. Jeder `cargo`-Aufruf läuft über
`scripts/cargo.sh` in einem gepinnten Container. `CARGO_HOME`, das
`target`-Verzeichnis und alle Caches bleiben unterhalb der Git-Wurzel.

Die verbindlichen Prüfungen vor einem Merge sind:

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

### Pflicht-Header für Shell-Skripte

Jedes Shell-Skript beginnt nach dem Shebang mit:

```text
# Linting: <Befehl oder Pfad>
# Testing: <Befehl oder Pfad>
# Frameworks: <Werkzeuge>
```

und setzt `set -euo pipefail`.

## 6. Definition of Done

Eine Aufgabe ist erst abgeschlossen, wenn:

- [ ] ein Feature-Branch und ein Worktree existieren,
- [ ] die Änderungen mit der Commit-Konvention des Projekts committed sind,
- [ ] alle lokalen Checks und Hooks grün sind,
- [ ] die Dokumentation (README/AGENTS.md) bei Bedarf aktualisiert ist,
- [ ] alle Gate-Voten (Test, Judge, Devil, Review, Dokumentation) im
  Task vorliegen und grün sind,
- [ ] der Branch mit `git merge --no-ff` in `main` gemerged ist,
- [ ] der Feature-Branch und der Worktree aufgeräumt sind,
- [ ] der Task auf `Done` gesetzt ist.

## Repository Map

Eine vollständige Codemap liegt unter `codemap.md` im Projektwurzelverzeichnis.

Vor jeder Aufgabe `codemap.md` lesen, um zu verstehen:

- Projektarchitektur und Einstiegspunkte
- Verantwortung der Ordner und Entwurfsmuster
- Datenfluss und Integrationspunkte zwischen den Modulen

Für tiefergehende Arbeit an einem Ordner zusätzlich dessen `codemap.md`
lesen.

## Referenzen

- [docs/index.md](docs/index.md) — Dokumentations-Index
- [docs/PROJECT.md](docs/PROJECT.md) — Ziele und Erfolgskriterien
- [docs/SPECS.md](docs/SPECS.md) — verbindliche fachliche Spezifikation
- [docs/principles.md](docs/principles.md) — verbindliche Grundprinzipien
- [docs/workflow.md](docs/workflow.md) — Branches, Commits, Worktrees und Workflow
- [docs/quality.md](docs/quality.md) — Hooks und Qualitätssicherung
- [docs/security.md](docs/security.md) — Sicherheitsregeln
- [docs/task-management.md](docs/task-management.md) — Aufgabenverwaltung
- [docs/project-start.md](docs/project-start.md) — Projektstart und Gates
- [docs/testing.md](docs/testing.md) — Teststrategie und Nachweise
- [docs/architecture.md](docs/architecture.md) — Komponenten und Datenfluss
- [docs/observability.md](docs/observability.md) — Observability
- [docs/lsp.md](docs/lsp.md) — Language Server und OpenCode-Konfiguration
- [docs/agents.md](docs/agents.md) — Agenten, Rollen und Presets
- [docs/communication.md](docs/communication.md) — Agent-Bus und Übergabe
- [docs/skills-review.md](docs/skills-review.md) — Skill-Review-Register
- [docs/tools.md](docs/tools.md) — Bezugsquellen und projektlokale Werkzeuge

---

*Diese Datei enthält die verbindlichen Regeln; Details leben in den verlinkten
Docs und werden bei Bedarf gepflegt.*
