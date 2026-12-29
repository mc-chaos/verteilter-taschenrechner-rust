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

## Projekt-Dokumentationscheck

`bash scripts/check-docs.sh --strict` prüft, ob alle Markdown-Dateien direkt
unter `docs/` (außer `index.md`) in `docs/index.md` verlinkt sind und ob die
relativen Links und Datei-Anker in `README.md` sowie `docs/**/*.md` auf
vorhandene Ziele zeigen. Externe URLs werden nicht geprüft. Ohne `python3`
entfällt die Ankerprüfung; ohne `--strict` meldet das Skript Befunde, endet
aber mit Exit `0`. Mit `--strict` führt ein Befund zu Exit `1`.

## Git-Hooks

Autohook wird mit `bash .githooks/autohook.sh install` eingerichtet. Der
Dispatcher läuft in Haupt-Checkout und Worktrees über gemeinsame Hook-
Einstiege. Er führt alle Skripte eines Hook-Typs aus und liefert den ersten
Fehlerstatus zurück. Die Skripte eines Hook-Typs laufen in lexikografischer
Reihenfolge.

| Hook | Prüfung |
|---|---|
| `commit-msg/010-conventional-commits` | Prüft zuerst den `Task:`-Trailer, sobald `backlog/` vorhanden ist; `Role: backlog` ist davon ausgenommen. Danach prüft es den Conventional-Commit-Betreff mit `conventional-pre-commit`, ersatzweise `uvx` mit `conventional-pre-commit==4.5.0`, zuletzt mit der integrierten Bash-Prüfung. Geprüft wird die übergebene Nachrichtendatei. Merge-Commit- und Revert-Betreffzeilen sind von der Conventional-Commit-Prüfung ausgenommen. |
| `commit-msg/060-role-write-scope` | Bash 4.4 oder neuer. Liest `Role:` ausschließlich aus dem Nachrichtenpfad, den Git als `$1` übergibt; kein Rückfall auf `COMMIT_EDITMSG`, Umgebungsvariable oder `HEAD`. Ab Projektstart ist der Trailer Pflicht. Außerhalb von Merge-Commits werden gestagte hinzugefügte, geänderte, umbenannte und kopierte Dateien gegen die Rolle geprüft; Löschungen werden nicht erfasst. Bei Merge-Commits bleibt der Trailer Pflicht, die Pfadprüfung entfällt. |
| `pre-commit/010-lint-and-format` | Prüft versionierte Shell-Dateien und Hooks mit ShellCheck (ohne `.agents/`), versionierte YAML-Dateien mit yamllint (ohne `backlog/` und `.agents/`) sowie versionierte JSON-Dateien mit `python3 -m json.tool` (ohne `.agents/`). Sind Rust-Dateien gestagt, laufen `scripts/cargo.sh fmt --all -- --check` und Clippy im gepinnten Container. Fehlende optionale Werkzeuge werden als Warnung gemeldet. |
| `pre-commit/020-hygiene` | Bash 4.4 oder neuer. Prüft gestagte Dateien auf Konfliktmarker, Case-Kollisionen gegen den Index und eine Größe über 1 MiB. `.agents/` ist ausgenommen; ein Befund blockiert den Commit. |
| `pre-commit/030-secret-scan` | Scannt den gestagten Diff zuerst mit lokalem gitleaks. Sonst nutzt der Hook das gepinnte Podman-Image `ghcr.io/gitleaks/gitleaks:v8.30.1`, wenn Podman und Image verfügbar sind und der Checkout kein Worktree ist. Sind beide verfügbar, aber der Checkout ein Worktree, meldet der Hook, dass der Podman-Pfad dort nicht nutzbar ist, und startet den erweiterten Minimal-Fallback. Sind weder lokales gitleaks noch Podman mit Image verfügbar, gibt es einen allgemeinen Hinweis und den Fallback, aber keine Worktree-spezifische Meldung. Treffer blockieren den Commit. |
| `pre-commit/050-markdown-links` | Bash 4.4 oder neuer. Bei gestagten Markdown-Dateien außer `.agents/` ruft der Hook – sofern `python3` verfügbar ist – `python3 scripts/check-relative-links.py` auf. Dieses Skript prüft alle versionierten Markdown-Dateien außer `.agents/` auf relative Links und Datei-Anker; externe URLs werden übersprungen. Fehlt `python3`, weist der Hook darauf hin und überspringt den Check. |
| `pre-commit/090-main-commit-guard` | Lehnt direkte Commits nur auf `main` ab. Detached HEAD und andere Branches sind nicht betroffen. Merge-Commits bleiben erlaubt, wenn der worktree-sicher ermittelte `MERGE_HEAD` existiert. |
| `pre-push/010-prevent-main-push` | Blockiert Pushes auf `main`, den über `origin/HEAD` ermittelten Default-Branch und zusätzliche `PROTECTED_BRANCHES`. Wenn `backlog/` existiert, prüft es außerdem das Task-Branch-Muster; `BRANCH_PATTERN` ersetzt es, `BRANCH_CHECK=off` schaltet diese Musterprüfung ab. |
| `pre-push/020-tag-version-consistency` | Gepushte `v*`-Tags müssen exakt `v` plus Version sein. Versionsquelle: `Cargo.toml`, `pyproject.toml`, `package.json`, `VERSION`. Fehlende Quelle oder Werkzeug wird als Hinweis übersprungen. |

Erweiterungen von Rollen oder Berechtigungen brauchen die ausdrückliche
Freigabe des Menschen vor der Umsetzung. Die verbindliche Regel steht in
[AGENTS.md](../AGENTS.md) Abschnitt 0.

Der Secret-Scan-Fallback prüft bekannte Muster und einfache Secret-Zuweisungen;
er ist kein Ersatz für gitleaks. In diesem Fallback ist `.agents/**`
ausgeschlossen. Die beiden gitleaks-Aufrufe oben haben im Hook-Skript keinen
entsprechenden Pfadausschluss.

### Abgleich mit `_tpl_Project`

Einige Template-Hooks und Hilfsskripte sind bewusst nicht übernommen:

- `pre-commit/040-typos`: typos ist nicht projektlokal installiert.
- `pre-commit/060-role-write-scope`: ersetzt durch den strengeren
  `commit-msg/060-role-write-scope`, der die Rolle ausschließlich aus `$1`
  liest und keinen `HEAD`- oder `COMMIT_EDITMSG`-Fallback nutzt.
- `pre-commit/070-project-start` und
  `scripts/lib/project-start-checks.sh`: das Marker-Modell
  `docs/projekt-start/` fehlt; der Hook würde Commits blockieren.
- `pre-commit/080-backlog-worktree`: passt nicht zum etablierten Workflow, in
  dem Backlog-Task-Dateien im Feature-Branch versioniert werden.
- `pre-push/040-conventional-commits-range`: redundant; das Projekt verwendet
  kein `cz`.
- `post-checkout`, `post-merge` mit uv-Synchronisierung und
  `pre-push/030-uv-lock-check`: Das Projekt nutzt kein Python-/uv-
  Paketmanagement (`pyproject.toml` und `uv.lock` fehlen); Python 3 wird für
  einzelne Skripte verwendet.
- Das Template-Skript `scripts/backlog-hygiene.sh` erwartet
  `milestone`/`Parent`, die das Projekt-Backlog-Schema nicht hat; der
  Testlauf meldete 229 Warnungen und `--strict` schlug fehl.
- `scripts/skills-review-check.sh` gleicht das Skill-Review-Register mit
  `skills-lock.json` ab. Im Standardlauf meldet es fehlende Einträge,
  abweichende Hashes und abgelehnte Skills als Warnungen; mit `--strict`
  führen Warnungen zu Exit `1`. `scripts/doctor.sh` führt den Abgleich als
  Advisory aus. Das Verhalten ist in
  `tests/unit/skills_review_check.bats` abgedeckt.

Projektbezogen beibehalten werden `scripts/doctor.sh`, `scripts/clean-tmp.sh`,
`scripts/normalize-markdown.sh` und `scripts/backlog.sh`.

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

## Projektprüfung und Prüfergebnisse

`scripts/doctor.sh` prüft Git-Repository und Konfiguration
(`.gitignore`, `.editorconfig`, `.yamllint`, `opencode.jsonc`,
`config/env-template`), die drei Hook-Wrapper (`pre-push`, `commit-msg`,
`pre-commit`), die Ausführbarkeit der Hook-Skripte und von
`.githooks/autohook.sh`, das Backlog, `skills-lock.json` sowie
`scripts/cargo.sh --version`. `core.hooksPath` wird angezeigt, wenn gesetzt.
Fehlende optionale Werkzeuge (`shellcheck`, `yamllint`, `bats`, `podman`,
`podman-compose`) sind Warnungen; echte Fehler führen zu Exit `1`, ansonsten
Exit `0`.

Prüfbefehle, Exit-Codes, Ergebnisse und Gate-Voten werden als Kommentare im
Backlog-Task dokumentiert.
