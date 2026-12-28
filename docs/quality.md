# Qualitätssicherung

[README.md](../README.md) → [docs/index.md](index.md) → **quality.md**

Pflichtprüfungen, Hooks und Formatregeln für den Merge.
Rückverweis: [AGENTS.md](../AGENTS.md).

## Pflichtbefehle vor dem Merge

Jeder Cargo-Aufruf erfolgt ausschließlich durch `scripts/cargo.sh` im
Toolchain-Container; Rust wird nicht auf dem Host installiert.
Das gepinnte Image wird aus `.tools/rust-toolchain.Containerfile` gebaut und
enthält `protoc` aus dem Paket `protobuf-compiler`, das tonic/prost für die
Codegenerierung des gRPC-Vertrags benötigt. Auch der Builder des
Frontend-Containerfiles installiert `protobuf-compiler`, da der Frontend-
gRPC-Client denselben Protobuf-Code während des Image-Builds generiert.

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

Kein Commit mit roten Prüfungen und kein Merge ohne grüne Checks.

## GitHub CI

Der Workflow in `.github/workflows/ci.yml` spiegelt
die Pflichtprüfungen oben (Pflichtbefehle vor dem
Merge) auf GitHub: Das Projekt liegt im Repository
`mc-chaos/verteilter-taschenrechner-rust` (Remote
`upstream`); der Workflow läuft bei Push, Pull Request und
`workflow_dispatch` (Pull Request #1 und #2 sind auf
diesem Weg gemergt worden). Er ersetzt die lokalen
Gates nicht — maßgeblich bleiben die lokalen Gates
oben, nicht ein späterer Workflow-Lauf.
Zusätzlich enthält nur der Job `lint` zwei Prüfungen,
die **nicht** in der Pflichtbefehlsliste oben stehen
(`scripts/check-markdownlint.sh` und
`python3 scripts/check-relative-links.py`): Sie sind
keine verbindlichen lokalen Pflichtbefehle vor dem
Merge, sondern werden lokal nur manuell ausgeführt,
wenn sie gebraucht werden (für die menschliche Abnahme
siehe [abnahme.md](abnahme.md), Schritt 1). Die
Berechtigung ist auf `contents: read` begrenzt,
Actions sind per Commit-SHA gepinnt, und der Workflow
enthält keine Secrets.

Die per `apt-get` installierten Pakete (u. a. `shellcheck`,
`yamllint`, `bats`, `podman`) tragen bewusst keinen
Versions-Pin (F-29): Ihre Versionen folgen dem gepinnten
Runner-Image `ubuntu-24.04`, dessen Paketstand sich mit
jedem Image-Update ändert. Ein Pin auf eine konkrete
apt-Version wäre nicht prüfbar und würde bei der
nächsten Runner-Aktualisierung brechen; der Pin ist das
Runner-Image selbst. Begründung: Header-Kommentar in
`.github/workflows/ci.yml`.

| Job | Enthaltene Befehle |
|---|---|
| `lint` | `shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*`; `yamllint .`; `scripts/check-markdownlint.sh` mit der im Workflow gepinnten `markdownlint-cli`-Version aus npm; `python3 scripts/check-relative-links.py` |
| `unit` | `bats tests/unit` (der Job installiert dafür `bats` und `python3-yaml`) |
| `rust` | Toolchain-Image mit Podman bauen; `scripts/cargo.sh fmt --all -- --check`; `scripts/cargo.sh clippy --workspace --all-targets -- -D warnings`; `scripts/cargo.sh test --workspace`; `scripts/cargo.sh test --manifest-path tests/Cargo.toml`; `bash .githooks/autohook.sh install`; `scripts/doctor.sh` |
| `robot-auth` | `scripts/run-robot.sh`; Timeout: 60 Minuten |

### Robot-Auth in CI, Playwright-E2E nicht

Die Auth-Akzeptanzsuite aus `tests/robot/` läuft im separaten
`robot-auth`-Job. Dieser startet den vollständigen Stack und erzeugt
Wegwerf-Secrets auf dem Runner; lokale Zugangsdaten werden nicht in den
Workflow übernommen. Der Job installiert `podman-compose==1.6.0` in einem
virtuellen Environment.

Die Playwright-E2E-Suite (`scripts/run-e2e.sh`) bleibt bewusst
außerhalb des Workflows. Sie verwendet die lokalen Zugangsdaten aus
`config/local-secrets.conf`; diese werden nicht als Workflow-Secrets
hinterlegt.

### Markdownlint-Baseline (0 im Skript, Ist: 0)

`scripts/check-markdownlint.sh` prüft alle
versionierten Markdown-Dateien (`git ls-files` mit
`*.md`, ausgenommen `backlog/` und `.agents/`) gegen
`.markdownlint.yaml` und verlangt `markdownlint` im
`PATH`. Die im Skript gesetzte Baseline beträgt
**0 Befunde** (`BASELINE=0` in
`scripts/check-markdownlint.sh:16`); der Ist-Befund
ist ebenfalls 0. Jeder neue Befund lässt den Lauf
fehlschlagen. Alle früheren Befunde sind behoben
(19× MD013 in `CHANGELOG.md`, MD009/MD031 in
`docs/SPECS.md`, 1× MD013 in `AGENTS.md`; siehe
F-25 in [findings.md](findings.md)).

Aktualisierung der Baseline: Befunde zuerst beheben.
Eine Anhebung ist nur für einen beabsichtigten,
nicht behebbaren Befund zulässig — dann `BASELINE`
und die Aufschlüsselung im Kommentar des Skripts
gemeinsam mitführen. Die Baseline nie still
anheben, um einen Lauf grün zu bekommen.

### Link-Check

`python3 scripts/check-relative-links.py` nutzt nur
die Python-Standardbibliothek. Geprüft werden alle
versionierten Markdown-Dateien außer `.agents/`
(`backlog/` ist eingeschlossen): Inline-Links,
Bilder und Referenzdefinitionen, aufgelöst relativ
zum Verzeichnis der Quelldatei — einschließlich
`<…>`-Ziele und Link-Titel, die vor der Prüfung
abgetrennt werden. Absolute URLs, `mailto:`/`tel:`
und reine Anker (`#…`) werden übersprungen;
Codeblöcke werden nicht ausgewertet. Eine Abfrage
(`?…`) wird abgetrennt. Bei `datei#anker` mit
Markdown-Ziel wird der Anker zusätzlich gegen die
Überschriften-Slugs des Zieldokuments geprüft
(GitHub-Schreibweise; duplizierte Überschriften
erhalten eine angehängte Nummer). Ein fehlender
Anker ist ebenso ein gebrochener Link wie eine
fehlende Zieldatei und führt zu Exit `1`. Abgedeckt
sind diese Fälle durch 10 Bats-Fälle in
`tests/unit/check_relative_links.bats` — darunter
die Gegenprobe, dass ein Anker auf `b.md#fehlt`
scheitert, obwohl die Zieldatei existiert.

## Git-Hooks

Autohook wird mit `bash .githooks/autohook.sh install` eingerichtet. Der
Dispatcher läuft in Haupt-Checkout und Worktrees über gemeinsame Hook-
Einstiege. Er führt alle Skripte eines Hook-Typs aus und liefert den ersten
Fehlerstatus zurück.

| Hook | Prüfung |
|---|---|
| `commit-msg/010-conventional-commits` | Conventional-Commit-Betreff; `conventional-pre-commit`, danach `uvx` mit `conventional-pre-commit==4.5.0`, danach integrierte Bash-Prüfung. Merge-Commits und Reverts sind erlaubt. |
| `commit-msg/060-role-write-scope` | Liest `Role:` ausschließlich aus dem Nachrichtenpfad, den Git als `$1` übergibt; kein Rückfall auf `COMMIT_EDITMSG`, Umgebungsvariable oder `HEAD`. Ab Projektstart ist der Trailer Pflicht. Außerhalb von Merge-Commits werden nur gestagte hinzugefügte, geänderte, umbenannte und kopierte Dateien gegen die Rolle geprüft; Löschungen werden nicht erfasst. Bei Merge-Commits bleibt der Trailer Pflicht, die Pfadprüfung entfällt. |
| `.githooks/hooks/pre-commit/010-prevent-main-commit` | Lehnt direkte Commits auf `main` ab; Merge-Commits mit vorhandenem `MERGE_HEAD` bleiben erlaubt. Läuft in Sortierreihenfolge vor `010-quality-checks` und `020-hygiene`. |
| `pre-commit/010-quality-checks` | Prüft versionierte Shell-Skripte und Hooks (Shellcheck; `.agents/` ausgenommen); versionierte YAML-Dateien (yamllint; `backlog/` und `.agents/` ausgenommen); versionierte JSON-Dateien (`python3 -m json.tool`; `.agents/` ausgenommen); den gestagten Diff im mehrstufigen Secret-Scan. Wenn Rust-Dateien gestagt sind, prüft der Hook `scripts/cargo.sh fmt --all -- --check` und `scripts/cargo.sh clippy --workspace --all-targets -- -D warnings`. Gefundene Secrets blockieren; fehlende optionale Werkzeuge werden als Warnung gemeldet. |
| `pre-commit/020-hygiene` | Konfliktmarker, Case-Kollisionen gegen den Index und Dateien über 1 MiB; `.agents/` ist ausgenommen; Befund blockiert. |
| `pre-push/010-prevent-main-push` | Blockiert Push auf `main` und den ermittelten Default-Branch; mit Backlog-Start prüft er das Task-Branch-Muster; `PROTECTED_BRANCHES`, `BRANCH_PATTERN` und `BRANCH_CHECK` konfigurieren die Branch-Prüfung. |
| `pre-push/020-tag-version-consistency` | Gepushte `v*`-Tags müssen exakt `v` plus Version sein. Versionsquelle: `Cargo.toml`, `pyproject.toml`, `package.json`, `VERSION`. Fehlende Quelle oder Werkzeug wird als Hinweis übersprungen. |

## Markdown- und Shell-Regeln

- Führende Markdown-Leerzeichen sind Vielfache von zwei.
- Fortsetzungszeilen unter nummerierten Listen und unter Aufzählungspunkten
  werden mit vier Leerzeichen eingerückt.
- Jedes Shell-Skript beginnt direkt nach dem Shebang mit den Headern:

  ```text
  # Linting: <Befehl oder Pfad>
  # Testing: <Befehl oder Pfad>
  # Frameworks: <Werkzeuge>
  ```

- Shell-Skripte setzen `set -euo pipefail`.
- Codeblöcke werden nicht durch Markdown-Normalisierung umformatiert.

## Doctor und Nachweise

`scripts/doctor.sh` prüft Git-Repository und Konfiguration
(`.gitignore`, `.editorconfig`, `.yamllint`, `opencode.jsonc`,
`config/env-template`), `pre-push`, `commit-msg` und `pre-commit`, ihre
Symlink-/Autohook-Wrapper und Ausführbarkeit, Backlog, `skills-lock.json`,
`scripts/cargo.sh --version`, optional verfügbare Werkzeuge und die
Ausführbarkeit von `.githooks/autohook.sh`. `core.hooksPath` wird angezeigt,
wenn gesetzt. Fehlende optionale Werkzeuge sind Warnungen; echte Fehler
führen zu Exit `1`, ansonsten Exit `0`.

Tests, relevante Befehle, Exit-Codes und Ausgabe werden im
Backlog-Task als Kommentar dokumentiert; die Gate-Voten
stehen im Task. Ein Verzeichnis `docs/nachweise/` existiert
im Repository nicht.
