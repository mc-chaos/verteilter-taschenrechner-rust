# Git-Workflow

[README.md](../README.md) → [docs/index.md](index.md) → **workflow.md**

Rückverweis: [AGENTS.md](../AGENTS.md).

## 1. Branches und Worktrees

Der Haupt-Checkout bleibt auf `main`. Jede Änderung gehört zu genau einem Task,
einem Feature-Branch und einem Worktree unter `worktrees/`. Worktree-Ordner und
Branch tragen denselben Namen.

Verbindliches Muster:

```text
^M[0-9]+(\.[0-9]+)?/task-[0-9]+(\.[0-9]+)?(-[a-z0-9-]+)?$
```

Beispiele: `M1/task-12`, `M2/task-7-fix-lychee`,
`M1.1/task-3.2`.

Der einmalige Bootstrap zum Anlegen von Milestone und Tasks darf auf `main`
stattfinden, da Task-IDs davor nicht existieren und ein Branch ohne Task-ID
dem Muster widerspräche. Danach gilt die Task-Pflicht ausnahmslos. Weitere
Backlog-Änderungen laufen in eigenem Worktree und Branch.

### Synchronisierung mit `origin/main`

Der lokale `main` wird regelmäßig mit `origin/main` synchronisiert,
spätestens zum Abschluss jedes Epics oder Meilensteins. Vor dem Start jedes
neuen Meilensteins ist dieser Prüfpunkt verpflichtend:

```bash
git fetch origin
git rev-list --left-right --count origin/main...main
```

Die Ausgabe muss `0` und `0` (durch ein Tabulatorzeichen getrennt) sein. Bei
jedem anderen Ergebnis wird der neue Meilenstein nicht gestartet. Noch nicht
in `origin/main` enthaltene lokale Commits werden über einen Feature-Branch
und Pull Request nach `origin/main` gebracht und nach grünen Gates gemergt.
Danach wird lokal
`git pull --ff-only origin main` ausgeführt und der Prüfpunkt wiederholt,
bis beide Branches übereinstimmen.

## 2. Merge-Regel

Direkte Commits auf `main` sind verboten. Nach grünen Gates erfolgt die
Integration lokal mit `git merge --no-ff`. Die Veröffentlichung nach
GitHub läuft über denselben Feature-Branch per Pull Request gegen
`main` – nie per Direkt-Push auf `main`. Pushes des Feature-Branches sind
Teil des normalen Workflows und brauchen keine separate menschliche
Freigabe. Der Remote heißt `upstream`
(`mc-chaos/verteilter-taschenrechner-rust`). Auf diesem Weg sind
beispielsweise Pull Request #1 und #2 gemergt worden.
Direkte Pushes auf `main` bleiben durch GitHub-Branch-Protection und den
`pre-push`-Hook gesperrt.

```bash
git switch main
git merge --no-ff M1/task-12
```

Für die GitHub-Veröffentlichung wird der Feature-Branch nach
`upstream` gepusht und per `gh pr create` als Pull Request gegen
`main` gestellt; gemergt wird nach grünen CI-Checks:

```bash
git push upstream M1/task-12
gh pr create --base main --head M1/task-12
```

Der Branch und Worktree werden nach erfolgreichem Merge aufgeräumt. Ein
Worktree mit nicht versionierten Änderungen wird nicht erzwungen entfernt.

```bash
git worktree remove worktrees/M1/task-12
# Ein entferntes Worktree-Verzeichnis kann als prunable Eintrag zurückbleiben.
# Ohne prune verweigert git branch -d das Löschen des Branches.
git worktree prune
git branch -d M1/task-12
```

## 3. Commit-Konvention

Commit-Betreff folgt Conventional Commits:

```text
<typ>(<bereich>)?: <beschreibung>
```

Zulässige Commit-Typen: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`,
`ci`, `build`, `perf`, `style`, `revert`, `bump`.

Jeder Commit enthält den `Role:`-Trailer. Sobald `backlog/` vorhanden ist,
verlangt `commit-msg/010-conventional-commits` zusätzlich `Task: <task-id>`;
ausgenommen ist `Role: backlog`. Der Hook prüft den Task-Trailer in der
übergebenen Nachrichtendatei, bevor er den Conventional-Commit-Betreff prüft.
Der Schreibhoheits-Hook liest `Role:` ebenfalls ausschließlich aus dem von
Git als `$1` übergebenen Nachrichtenpfad. Details zu den Prüfungen stehen in
[quality.md](quality.md#git-hooks).

```text
Role: governance
Task: <task-id>
```

Task-ID im Trailer entspricht dem Task des Branches. Englische Typen und
Bezeichner, deutsche Dokumentation und Fehlermeldungen.

## 4. Versionierung

SemVer (`MAJOR.MINOR.PATCH`) ist verbindlich. Versionsquelle ist die erste
vorhandene Datei in dieser Reihenfolge: `Cargo.toml` (`[package].version`),
`pyproject.toml`, `package.json`, `VERSION`. Tags verwenden `vX.Y.Z`.
`CHANGELOG.md` folgt Keep a Changelog und wird pro Task aktualisiert.

## 5. Hooks

Nach einem frischen Klon werden die Hooks manuell installiert:

```bash
bash .githooks/autohook.sh install
```

Autohook installiert Hook-Einstiege im gemeinsamen Git-Hook-Verzeichnis und
funktioniert dadurch in Worktrees. Für einen Hook-Typ führt es alle
zugehörigen Skripte in Sortierreihenfolge aus und gibt den ersten
Fehler-Exit-Code zurück. `post-index-change` und
`reference-transaction` sind standardmäßig ausgenommen.

`pre-commit/090-main-commit-guard` lehnt direkte Commits nur auf `main` ab;
Detached HEAD und andere Branches sind nicht betroffen. Merge-Commits aus
`git merge` bleiben erlaubt, wenn `MERGE_HEAD` über
`git rev-parse --path-format=absolute --git-path MERGE_HEAD` gefunden wird.
Der `pre-push`-Schutz gegen Pushes auf `main` bleibt zusätzlich bestehen.
Details zu den Hooks stehen in [quality.md](quality.md#git-hooks).

## 6. Projektlokale Toolchain

Die Rust-Toolchain läuft ausschließlich im Container über
`scripts/cargo.sh`; der Host hat kein Rust. `CARGO_HOME`, `target` und Caches
bleiben unterhalb der Git-Wurzel. Die verpflichtenden Cargo-Prüfungen stehen
in [quality.md](quality.md).

## 7. Schreibhoheit der Rollen

Ein Branch gehört genau einer Rolle. Fremde Dateien werden über einen Task an
die zuständige Rolle übergeben. Smith und Prover schreiben nicht ineinander.
Der Hook `commit-msg/060-role-write-scope` liest `Role:` ausschließlich aus
der Commit-Nachricht, deren Pfad Git als `$1` übergibt. Ab Projektstart ist
der Trailer Pflicht. Außerhalb von Merge-Commits werden nur gestagte
hinzugefügte, geänderte, umbenannte und kopierte Dateien gegen die Rolle
geprüft; Löschungen werden nicht erfasst. Bei Merge-Commits bleibt der Trailer
Pflicht, die Pfadprüfung entfällt.

Erweiterungen von Rollen oder Berechtigungen brauchen die ausdrückliche
Freigabe des Menschen vor der Umsetzung. Danach werden zuerst die
Rollentabelle, dann der Hook und zuletzt die Host-Berechtigungen gepflegt.
Die verbindliche Regel steht in [AGENTS.md](../AGENTS.md) Abschnitt 0.

| Rolle | Schreibrecht | Agent |
|---|---|---|
| `orchestrator` | `AGENTS.md`, Codemap-Dateien (`.slim/codemap.json`, `codemap.md`, `*/codemap.md`), `backlog/**` über die freigegebenen Backlog-Werkzeuge | `orchestrator` |
| `governance` | `docs/`, `README.md`, `CHANGELOG.md`, `SECURITY.md`, `.agents/`, `CLAUDE.md` | `chronicler`, `documenter` |
| `smith` | `src/`, `crates/`, `proto/`, `services/backend/`, `services/frontend/`, `services/webui/`; Manifeste: `Cargo.toml`, `Cargo.lock`, `package.json`, `pyproject.toml`, `uv.lock`, `tsconfig.json`, `tests/Cargo.toml` | `smith` |
| `prover` | `tests/` ohne Manifeste | `prover` |
| `warden` | `podman-compose.yml`, `config/`, `services/db/`, `services/otel/`, `scripts/`, `.githooks/`, `.github/`, `.cursorrules`, `.opencode/`, `.tools/`, `opencode.jsonc`, `.megalinter.yaml`, `.markdownlint.yaml`, `.yamllint`, `.gitignore`, `.editorconfig`, `.dockerignore`, `.containerignore`, `skills-lock.json`, Beispiel-Umgebungsdatei | `warden` |
| `backlog` | `backlog/` | `fast-generic` |

Die Pull-Request-Vorlage liegt in `.github/PULL_REQUEST_TEMPLATE.md`; sie
verweist für Prüfnachweise auf den Kommentar im Backlog-Task. Die versionierten
Pointer `.github/copilot-instructions.md` und `.cursorrules` verweisen auf
`AGENTS.md` und definieren keine zusätzlichen Projektregeln.

Der Orchestrator darf `AGENTS.md` und die Codemap-Dateien
(`.slim/codemap.json`, `codemap.md`, `*/codemap.md`) pflegen. Außerdem darf er
`backlog/**` mit `backlog` und `scripts/backlog.sh` lesen und verwalten sowie
`git log` zur Historie verwenden. Die Host-Konfiguration erlaubt dafür in
`bash` und `shell` nur die Muster `backlog *`, `*backlog.sh*`, `git log*` und
`*codemap.mjs*`; alle anderen Befehle bleiben gesperrt. Das ist eine erste,
aber umgehbare Schranke: Die Muster werden gegen den ganzen Befehlsstring
geprüft, und `*` kann auch `;` und `&&` umfassen. Hook und Test-Gate setzen
deshalb die Schreibhoheit durch; die Host-Schranke ist kein Ersatz dafür.
Vor dem Start einer Lane lässt der Orchestrator den Index-Zustand (`git status`)
durch `fast-generic` prüfen. Andere Git- und Shell-Befehle führt weiterhin
`fast-generic` aus. Voten anderer Rollen formuliert oder transkribiert der
Orchestrator nicht. Vor jedem Commit prüft die Rolle den Diff auf
Schreibhoheit. Tasks mit mehreren Schreibbereichen werden zerlegt. Zu
`.opencode/` bei `warden` gehören die versionierten portablen Dateien:
`plugins/`, `commands/`, `.opencode/oh-my-opencode-slim.json`, der
Orchestrator-Prompt-Anhang
`.opencode/oh-my-opencode-slim/orchestrator_append.md` und
`.opencode/omoslim-free-model-config/`, soweit vorhanden. Nicht versionierte
lokale OpenCode-Konfiguration, Caches und Backups bleiben ignoriert (siehe
`AGENTS.md` Abschnitt 3).
Die Tabelle in `AGENTS.md` führt `.opencode/` und die Codemap-Pfade
ebenfalls; beide Tabellen und der Hook stimmen überein (F-41 in
[findings.md](findings.md)).

Die acht Agenten `judge`, `orchestrator`, `smith`, `prover`, `warden`,
`chronicler`, `documenter` und `fast-generic` erhalten ihre nativen
Berechtigungen in `opencode.jsonc` unter `agents.<id>.permissions`.
Jeder Eintrag ist ein Objekt aus `action`, `resource` und `effect`.
Am Ende jeder Permission-Liste erlauben vier Regeln den externen Pfad
`~/opencode/opencode-slim-test/_tpl_Project/*` für `external_directory` und
verweigern dort `edit`, `write` und `apply_patch`. Damit können alle Agenten
das Template-Repository lesen; Änderungen über diese Schreibwerkzeuge bleiben
auch für Agenten mit anderweitigen Schreibfreigaben gesperrt. Die übrigen
`read`-, `env`- und Shell-Regeln bleiben unverändert.
Für `warden` ergänzen vier `edit`-/`write`-Freigaben den Zugriff auf
`skills-lock.json` und `worktrees/**/skills-lock.json`; sie stehen vor den
abschließenden `_tpl_Project`-Schreibverweigerungen. Diese Änderung an den
Host-Berechtigungen wird erst nach einem Host-Reload wirksam.
Die bestehende Reihenfolge und der Inhalt der Permission-Listen wurden
1:1 migriert. `.opencode/oh-my-opencode-slim.json` enthält weiterhin
Prompts, Skills, Modelle und Presets, aber keine Agent-`permission`-Blöcke
mehr; oh-my-opencode-slim lehnt diese seit Version 3.0.10 ab. Das frühere
Top-Level-Objekt `agent.orchestrator.permission` in `opencode.jsonc` wurde
ebenfalls entfernt. Die getrennten Shell-Muster oben sowie die Prüfung
durch Hook und Test-Gate bleiben unverändert.

## 8. Selbstgeschlossenheit

Alle Dateien, Caches, temporären Daten und Worktrees bleiben unterhalb der
Git-Wurzel. Kein Projektbefehl schreibt nach System-Temp, ins Home-Verzeichnis
oder in fremde Projekte. Ein Task darf seine zugehörigen temporären Daten nach
Abschluss entfernen.
