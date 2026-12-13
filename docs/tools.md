# Werkzeuge und Bezugsquellen

[README](../README.md) → [docs/index.md](index.md) → **tools.md**

## 1. Zweck und Geltungsbereich

Diese Datei führt die Bezugsquellen und die Binary-Werkzeuge des Projekts. Sie
ist die Pflegestelle für alles, was das Projekt von außen bezieht oder als
Binary bereitstellt: Agent Skills, Language Server, Container-Images und
Werkzeuge, die die Hooks aufrufen.

**Bewusst ohne Versionsnummern.** Hier steht, woher etwas kommt und wie es
projektlokal beschafft wird — nicht, in welcher Version. Versionsangaben in
einer Dokumentation veralten schneller, als sie gepflegt werden, und führen
dazu, dass veraltete Versionen installiert werden. Wo eine Version festgehalten
werden muss, gehört sie in die Abhängigkeitsdatei des Projekts
(`package.json`, `pyproject.toml`) oder in `skills-lock.json`, das Commits
pinnt. Die Hooks pinnen ihre Container-Images im Code; auch diese Datei nennt
nur die Quelle.

## 2. Bezugsquellen

| Gegenstand | Quelle | Lizenz | Ablage im Projekt |
| --- | --- | --- | --- |
| Agent Skills | je Skill in `skills-lock.json` und [suggested_skills.md](suggested_skills.md) | je Quelle, als `LICENSE` im Skill-Verzeichnis | `.agents/skills/<name>/` |
| Language Server | siehe Abschnitt 3 | je Werkzeug | `.tools/` oder `node_modules/` |
| Container-Image des Secret-Scans | `ghcr.io/gitleaks/gitleaks` | Image | wird bei Bedarf geladen, nicht versioniert |

## 3. Binary-Werkzeuge

Alle Werkzeuge werden projektlokal beschafft; globale Installationen sind nicht
zulässig (siehe [AGENTS.md](../AGENTS.md), Abschnitt 5).

| Werkzeug | Zweck | Projektlokale Beschaffung | Aufruf |
| --- | --- | --- | --- |
| `pyright` | Language Server für Python | `npm install --save-dev pyright` | `npx pyright-langserver --stdio` |
| `python-lsp-server` | Alternative für Python | `uv add --dev python-lsp-server` | `uv run pylsp` |
| `typescript-language-server` | Language Server für TypeScript und JavaScript | `npm install --save-dev typescript-language-server typescript` | `npx typescript-language-server --stdio` |
| `gopls` | Language Server für Go | `go get -tool golang.org/x/tools/gopls@latest` (Go ab 1.24) | `go tool gopls` |
| `marksman` | Language Server für Markdown | Release-Binary nach `.tools/marksman` legen | `.tools/marksman server` |
| `vscode-json-languageserver` | Language Server für JSON | `npm install --save-dev vscode-json-languageserver` | `npx vscode-json-languageserver --stdio` |
| `yaml-language-server` | Language Server für YAML | `npm install --save-dev yaml-language-server` | `npx yaml-language-server --stdio` |
| `bash-language-server` | Language Server für Bash | `npm install --save-dev bash-language-server` | `npx bash-language-server start` |
| `dockerfile-language-server-nodejs` | Language Server für Dockerfiles | `npm install --save-dev dockerfile-language-server-nodejs` | `npx docker-langserver --stdio` |
| `robotframework-lsp` | Language Server für Robot Framework | `uv add --dev robotframework-lsp` | `uv run robotframework_ls` |
| `rust-analyzer`, `jdtls`, `clangd` | Language Server ohne Paketmanager | Binary nach `.tools/` legen | Pfad in `opencode.jsonc` |
| `gitleaks` | Secret-Scan im `pre-commit`-Hook | lokal oder als Podman-Image | vom Hook aufgerufen |
| `yamllint` | YAML-Prüfung im `pre-commit`-Hook | `uv add --dev yamllint` | `uv run yamllint` |
| `markdownlint-cli` | Markdown-Prüfung durch `scripts/check-markdownlint.sh` | Quelle npm; im CI-Workflow in ein temporäres Prefix installiert, Version dort gepinnt | `markdownlint` im `PATH`, dann `scripts/check-markdownlint.sh` |
| `python3` (stdlib) | Relativer-Link-Check durch `scripts/check-relative-links.py` | keine Beschaffung; nur Standardbibliothek, Interpreter aus Host oder CI-Image | `python3 scripts/check-relative-links.py` |

`markdownlint-cli` steht nicht in `package.json`:
Die Version ist im Workflow
(`MARKDOWNLINT_VERSION` in `.github/workflows/ci.yml`)
gepinnt und wird dort mit
`npm install --no-save --prefix …` projektlokal in
ein temporäres Verzeichnis installiert. Lokal muss
`markdownlint` im `PATH` liegen, sonst bricht
`scripts/check-markdownlint.sh` mit Exit `1` ab.
Zum Link-Check siehe [quality.md](quality.md#github-ci).

### Lockfile und Reproduzierbarkeit

`package-lock.json` wird nicht versioniert. Der Rollen-Hook ordnet das
Lockfile keiner Rolle zu (siehe [AGENTS.md](../AGENTS.md), Abschnitt 0);
`package.json` bleibt versioniert. Folge: `npm install` reproduziert die
`^`-Ranges aus `package.json`, nicht exakt gepinnte Versionen. Wer eine
reproduzierbare Installation braucht, erzeugt lokal ein Lockfile und prüft
die aufgelösten Versionen; versioniert wird es nicht.

### Beschaffung der `.tools/`-Binaries

1. Release-Binary herunterladen (`marksman`, `rust-analyzer`).
2. Nach `.tools/marksman` bzw. `.tools/rust-analyzer` legen.
3. Ausführbar machen (`chmod +x`).
4. Aufruf prüfen (`.tools/marksman server`, Pfad in `opencode.jsonc`).

Details und Besonderheiten (Quarantäne auf macOS, Projektwurzelordner)
stehen in den Abschnitten zu den einzelnen Werkzeugen unten.

### Eingerichtete Server in opencode.jsonc

Die folgenden Server sind in `opencode.jsonc` verdrahtet.
Ablage wie in der Tabelle oben: Node-basierte Server in `node_modules/`,
Binaries in `.tools/`.

| Server-Key | Werkzeug | Ablage |
| --- | --- | --- |
| `typescript` | `typescript-language-server` | `node_modules/` |
| `yaml` | `yaml-language-server` | `node_modules/` |
| `bash` | `bash-language-server` | `node_modules/` |
| `json` | `vscode-json-languageserver` | `node_modules/` |
| `dockerfile` | `dockerfile-language-server-nodejs` (`docker-langserver`) | `node_modules/` |
| `markdown` | `marksman` | `.tools/marksman` |
| `rust` | `rust-analyzer` | `.tools/rust-analyzer` |

### Marksman

Marksman ist ein eigenständiges Binary; die Releases liefern fertige Binaries
für Linux, macOS und Windows. Nach dem Download umbenennen, ausführbar machen
und nach `.tools/marksman` legen. `.tools/` ist in der `.gitignore`
ausgenommen. Auf macOS blockiert die Quarantäne das Binary; dann hilft
`xattr -d com.apple.quarantine .tools/marksman`.

Marksman braucht einen Projektwurzelordner: Entweder ein Git-Repository oder
eine `.marksman.toml` im Wurzelverzeichnis. Ohne sie arbeitet der Server im
Einzeldateimodus und findet keine Verweise über Dateigrenzen hinweg.

### robotframework-lsp

Das PyPI-Paket heißt `robotframework-lsp`, das Kommando dagegen
`robotframework_ls` — mit `ls`, nicht `lsp`. Der Server startet ohne Flag über
stdio; `--tcp`, `--host` und `--port` sind nur für einen TCP-Betrieb gedacht.
Lizenz: Apache-2.0. Das Paket zieht `robotframework` als Abhängigkeit nach.

Die Projektbeschreibung auf PyPI weist darauf hin, dass der Server vorrangig
für die Kunden von Robocorp und Sema4.ai gepflegt wird und die Unterstützung
für die neuesten Robot-Framework-Versionen nicht garantiert ist. Ein Projekt
prüft den Start deshalb mit einem Testaufruf, bevor es sich darauf verlässt.

### `uvx` als Ausweichweg

`commit-msg/010` nutzt `uvx` als Ausweichweg für
`conventional-pre-commit`. Der Hook bevorzugt das lokal installierte Werkzeug
und fällt erst dann auf `uvx` zurück. `uvx` führt das Werkzeug in einer
isolierten Cache-Umgebung aus und legt keine Projektabhängigkeit an: Es ist
damit kein projektlokaler Bezug, aber auch keine globale Installation.

## 4. Pflege

- Jedes neue Werkzeug und jede neue Bezugsquelle bekommt eine Zeile in
  Abschnitt 2 oder 3 — ohne Versionsnummer.
- Wird eine Version gebraucht, gehört sie in die Abhängigkeitsdatei oder in
  `skills-lock.json`, nicht hierher.
- Ändert sich die Beschaffung eines Werkzeugs, wird die Zeile angepasst und
  der Aufruf in `opencode.jsonc` oder im Hook geprüft.
- Die Konfiguration der Language Server steht in [lsp.md](lsp.md); diese Datei
  führt nur die Beschaffung.

## 5. Bezug zu anderen Dokumenten

- [lsp.md](lsp.md) — wie Language Server konfiguriert werden
- [suggested_skills.md](suggested_skills.md) — Agent Skills und ihre Quellen
- `skills-lock.json` — gepinnte Commits der Skills
- [quality.md](quality.md) — Hooks und Prüfwerkzeuge
