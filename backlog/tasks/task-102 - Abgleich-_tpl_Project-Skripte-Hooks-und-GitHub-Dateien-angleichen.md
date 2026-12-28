---
id: TASK-102
title: 'Abgleich _tpl_Project: Skripte, Hooks und GitHub-Dateien angleichen'
status: To Do
assignee: []
created_date: '2026-12-28T12:22:47Z'
updated_date: '2026-12-28T20:58:19Z'
field_updated_at:
  content: '2026-12-28T20:58:19.480Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 220000
workflow_history:
  - at: '2026-12-28T12:22:47Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich mit _tpl_Project (Stand 2026-12-28). Fehlende Skripte: scripts/backlog-hygiene.sh, scripts/check-docs.sh, scripts/skills-review-check.sh, scripts/lib/project-start-checks.sh. Abweichende Skripte: scripts/doctor.sh, scripts/clean-tmp.sh, scripts/normalize-markdown.sh. Hooks vorhanden: autohook, commit-msg/010-conventional-commits, commit-msg/060-role-write-scope, pre-commit/010-quality-checks, pre-commit/020-hygiene, pre-push/010-prevent-main-push, pre-push/020-tag-version-consistency. In Arbeit (TASK-100): pre-commit/010-prevent-main-commit (entspricht dem Template-Hook 090-main-commit-guard, andere Nummer und Name). Es fehlen: pre-commit/030-secret-scan, 040-typos, 050-markdown-links, 060-role-write-scope (als pre-commit, Template-Nummerierung), 070-project-start, 080-backlog-worktree sowie pre-push/040-conventional-commits-range; 010-quality-checks entspricht 010-lint-and-format des Templates. Fehlende Dateien: .github/PULL_REQUEST_TEMPLATE.md, .github/copilot-instructions.md, .cursorrules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Fehlende Skripte uebernommen oder projektspezifisch begruendet ausgelassen
- [ ] #2 Hooks und bats-Tests auf Template-Stand gebracht (Nummerierung, fehlende Hooks, 090 mit E2-Task)
- [ ] #3 .github/PULL_REQUEST_TEMPLATE.md, .github/copilot-instructions.md, .cursorrules ergaenzt
- [ ] #4 Doku (Hook-Tabelle, quality.md) und CHANGELOG aktualisiert, Gates gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T20:57:05Z

---

Test-Gate TASK-102: PASS (HEAD 419c55d, Branch M13/task-102-skripte-hooks-github, Basis 11a61d1).

Startlage: git status --porcelain leer; .tpl-reference/ nicht vorhanden; Worktree-HEAD 419c55d.

Rollen-Hoheit je Commit (alle mit Task: TASK-102, Pfade rollenkonform):
- 518879e Role=prover: tests/unit/warden_scope.bats.
- 1e77369 Role=warden: .cursorrules, .githooks/hooks/commit-msg/060-role-write-scope, .github/PULL_REQUEST_TEMPLATE.md, .github/copilot-instructions.md, opencode.jsonc.
- 3de76b7 Role=orchestrator: AGENTS.md.
- 7926ce8 Role=prover: 5 Dateien unter tests/unit/.
- 7bbed8c Role=warden: .githooks/hooks/* (inkl. Rename 010-quality-checks -> 030-secret-scan), scripts/check-docs.sh, .github/workflows/ci.yml.
- ba30dfc Role=orchestrator: scripts/codemap.md.
- 419c55d Role=governance: docs/quality.md, docs/workflow.md, docs/security.md, README.md, CHANGELOG.md.
Keine Manifeste/Test-Manifeste, keine fremden Rollen, keine Abweichungen. Keine Secrets im Diff (gitleaks-Binaer auf Host nicht installiert; Regex-Scan ueber git diff 11a61d1..HEAD fand nur fachliche Erwaehnungen von secret/token in Code/Doku/Tests, keine Zugangsdaten).

Pflichtpruefungen (cwd Worktree, alle Exit 0 gegen HEAD 419c55d):
- scripts/cargo.sh fmt --all -- --check -> Exit 0; Log /tmp/opencode/task102-validator-fmt.log
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings -> Exit 0; Log /tmp/opencode/task102-validator-clippy.log
- scripts/cargo.sh test --workspace -> Exit 0 (33 passed, 0 failed); Log /tmp/opencode/task102-validator-test-workspace.log
- scripts/cargo.sh test --manifest-path tests/Cargo.toml -> Exit 0 (alle Suites ok, 0 failed, 1 ignored); Log /tmp/opencode/task102-validator-test-tests.log
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> Exit 0; Log /tmp/opencode/task102-validator-shellcheck.log
- yamllint . -> Exit 0; Log /tmp/opencode/task102-validator-yamllint.log
- bats tests/unit -> Exit 0 (245 ok, 0 not ok); Log /tmp/opencode/task102-validator-bats-unit.log
- scripts/doctor.sh -> Exit 0 (Projektbasis gesund); Log /tmp/opencode/task102-validator-doctor.log
- markdownlint AGENTS.md README.md CHANGELOG.md docs -> Exit 0; Log /tmp/opencode/task102-validator-markdownlint.log
- python3 scripts/check-relative-links.py -> Exit 0 (496 Links, 0 gebrochen); Log /tmp/opencode/task102-validator-links.log
- bash scripts/check-docs.sh --strict -> Exit 0 (Index ok, 449 Links/Anker gueltig); Log /tmp/opencode/task102-validator-checkdocs.log
- JSONC-Parse opencode.jsonc (Node mit Kommentarstripp): gueltig, Exit 0; Top-Level-Keys unveraendert [$schema, lsp, mcp, agents]; agents.orchestrator.permissions vorhanden; git diff --numstat 6 0 (nur 6 Zeilen warden-Ergaenzungen fuer edit/write/apply_patch auf .cursorrules und worktrees/**/.cursorrules); .github/** und worktrees/**/.github/** erhalten; _tpl_Project-Regeln (4 pro Agent) unveraendert am Listenende aller 8 Agenten.

TASK-102-spezifisch:
- Fokussierte Bats (6 Dateien): 43 ok, 0 Fail; Log /tmp/opencode/task102-validator-bats-focused.log. Einzeln: prevent_main_commit.bats 8 ok, commit_msg_task_trailer.bats 4 ok, check_docs.bats 4 ok, pre_commit_markdown_links.bats 4 ok, pre_commit_secret_scan.bats 3 ok, warden_scope.bats 20 ok.
- git ls-files -s: 090-main-commit-guard, 010-lint-and-format, 030-secret-scan, 050-markdown-links, scripts/check-docs.sh alle Modus 100755; alte 010-prevent-main-commit und 010-quality-checks existieren nicht mehr.
- bash -n auf alle Hooks/Skripte: OK, keine Syntaxfehler.
- Pointer .cursorrules und .github/copilot-instructions.md je 3 Zeilen, nur Verweis auf AGENTS.md; .github/PULL_REQUEST_TEMPLATE.md ohne docs/nachweise-Referenz.
- AGENTS.md/docs/workflow.md: warden-Scope .github/ und .cursorrules, 090-main-commit-guard, Pointer-Ausnahme dokumentiert; verbliebene Nennungen von 010-prevent-main-commit/010-quality-checks nur in Tests (Negativpruefung) und CHANGELOG (historisch gekennzeichnet).
- Keine .tpl-reference-Reste; absichtlich fehlende Template-Dateien (040-typos, pre-commit 060/070/080, pre-push 040, post-*, backlog-hygiene.sh, skills-review-check.sh, lib/project-start-checks.sh) nicht angelegt.
- Endzustand: git status --porcelain leer, nur ignorierte target/ und tmp/.

Hinweis: Nach dem Merge von opencode.jsonc (neue warden-Permissions) ist ein Reload-/Neustart-Gate der Host-Session noetig, damit die erweiterten Berechtigungen wirksam werden.

---

author: validator
created: 2026-12-28T20:57:10Z

---

Delta-Test-Gate TASK-102: PASS zu HEAD 6cbe2f0 (Delta 419c55d..6cbe2f0) und erneutes Delta-Test-Gate TASK-102: PASS zu HEAD 91b87ed (Delta 6cbe2f0..91b87ed).

Delta 1 (419c55d..6cbe2f0):
- git status --porcelain leer (vor/nach Checks); git log --oneline: 6cbe2f0 docs: clarify link hook scope and Python note (TASK-102); git diff --stat: nur docs/quality.md (+4/-2); git diff-tree --name-status: nur M docs/quality.md.
- Trailer Role: governance, Task: TASK-102; Rollen-Hoheit ok (docs/ gehoert governance); keine weiteren Dateien, keine Secrets.
- markdownlint AGENTS.md README.md CHANGELOG.md docs -> Exit 0; Log /tmp/opencode/task102-validator-delta-markdownlint.log
- python3 scripts/check-relative-links.py -> Exit 0 (496 Links, 0 gebrochen); Log /tmp/opencode/task102-validator-delta-links.log
- bash scripts/check-docs.sh --strict -> Exit 0 (Index ok, 449 Links/Anker gueltig); Log /tmp/opencode/task102-validator-delta-checkdocs.log

Delta 2 (6cbe2f0..91b87ed):
- git status --porcelain leer (vor/nach Checks); git log --oneline: 91b87ed docs: clarify secret scan worktree fallback wording (TASK-102); git diff --stat: docs/quality.md +1/-1 und docs/security.md +12/-9 (gesamt +13/-10); git diff-tree --name-status: nur M docs/quality.md, M docs/security.md.
- Trailer Role: governance, Task: TASK-102; Rollen-Hoheit ok (docs/ gehoert governance); keine weiteren Dateien; keine Secrets im Delta (Regex-Treffer nur fachliche Secret-Scan-/gitleaks-/Token-Erwaehnungen in der Doku).
- markdownlint AGENTS.md README.md CHANGELOG.md docs -> Exit 0; Log /tmp/opencode/task102-validator-delta2-markdownlint.log
- python3 scripts/check-relative-links.py -> Exit 0 (496 Links, 0 gebrochen); Log /tmp/opencode/task102-validator-delta2-links.log
- bash scripts/check-docs.sh --strict -> Exit 0 (Index ok, 449 Links/Anker gueltig); Log /tmp/opencode/task102-validator-delta2-checkdocs.log

Beide Deltas betreffen nur Doku; Code-/Hook-/Config-Stand entspricht weiter HEAD 419c55d (dortiges PASS gilt weiter). Keine Datei durch Validator geaendert, kein Commit/Push.

---

author: paladin
created: 2026-12-28T20:58:14Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review-Votum TASK-102: PASS (finales Votum; Merge-Freigabe ja, vorbehaltlich gruener Gates).

Review-Gegenstand: Worktree M13/task-102-skripte-hooks-github, Branch M13/task-102-skripte-hooks-github, Basis 11a61d1, gepruefte HEADs 419c55d, 6cbe2f0, 91b87ed. Read-only Review ohne Shell; Diff aus Task-Beschreibung, Commit-Liste und finalem Dateistand rekonstruiert.

Pruefpunkte (Korrektheit/Exaktheit):
- Hook-Renames/Neue Hooks korrekt umgesetzt: pre-commit/010-quality-checks -> 010-lint-and-format + neuer 030-secret-scan; pre-commit/010-prevent-main-commit -> 090-main-commit-guard; neuer pre-commit/050-markdown-links; keine Alt-Reste (010-quality-checks, 010-prevent-main-commit, pre-commit/060) im Baum.
- commit-msg/010-conventional-commits erzwingt Task:-Trailer ab backlog/ mit Role: backlog-Ausnahme, prueft ausschliesslich $1, vor der Conventional-Pruefung; Beispiel Task: TASK-102 vorhanden.
- Bash-4.4-Guards korrekt in commit-msg/060-role-write-scope und pre-commit/020-hygiene (beide nutzen mapfile -d ''); 050-markdown-links traegt denselben Guard zusaetzlich. set -euo pipefail durchgaengig.
- 090-main-commit-guard worktree-sicher ueber git rev-parse --path-format=absolute --git-path MERGE_HEAD; Detached HEAD und Nicht-main-Branches ausgenommen; Merge erlaubt.
- 030-secret-scan dreistufig (gitleaks -> gepinntes Podman-Image -> erweiterter Minimal-Fallback) inkl. Google-API-Key, ${}-Referenz-/$VAR-Ausnahme; Worktree-Podman-Pfad wird ausdruecklich gemeldet, nicht still verschluckt. Kein doppelter Secret-Scan (nur in 030).
- scripts/check-docs.sh --strict (Index-Verlinkung, relative Links, Anker) korrekt; --strict -> Exit 1.
- Auslassungen aus _tpl_Project vollstaendig und plausibel begruendet (040-typos, 060 pre-commit, 070/080, pre-push/040, uv-Sync/uv-lock, backlog-hygiene.sh, skills-review-check.sh); beibehaltene Skripte (doctor.sh, clean-tmp.sh, normalize-markdown.sh, backlog.sh) dokumentiert.

Sicherheit/Rollen:
- warden-Scope .github/ + .cursorrules konsistent in AGENTS.md Abschnitt 0, Hook 060:101, docs/workflow.md:163 und opencode.jsonc. .cursorrules ist Exakt-Match (.cursorrules.bak abgelehnt); keine Ausweitung auf andere Rollen.
- 060-role-write-scope liest Role: ausschliesslich aus $1, kein COMMIT_EDITMSG-/env-/HEAD-Fallback; Merge-Commit-Ausnahme explizit, keine stille Schwaechung.
- Minimale PATH-Fallbacks via command -v; keine Kommando-Injektion (kein eval, sauberes Quoting, podman run -v aus git-Pfad gequotet). Keine Secrets im Diff (einziger Treffer: Regex-Muster in 030-secret-scan:60; die Beispiel-Umgebungsdatei enthaelt ausschliesslich replace-me-Platzhalter).

Tests (nicht vakuum): warden_scope.bats (3 Ebenen inkl. echtem Hook + statischer opencode.jsonc-Auswertung + Dateipruefung), prevent_main_commit.bats (echtes git commit, HEAD-unveraendert-Gegenprobe, Worktree-Faelle (f)/(g)), commit_msg_task_trailer.bats (RED dokumentiert + Gegenprobe), check_docs.bats (Gegenprobe Exit 0), pre_commit_markdown_links.bats, pre_commit_secret_scan.bats (je Gegenprobe). Bestehende Tests (role_write_scope.bats u. a.) ohne kollidierende Erwartungen.

Doku/CHANGELOG: docs/quality.md (Hook-Tabelle + Auslassungen + doctor-Abschnitt), docs/workflow.md Abschnitt 7, docs/security.md, README.md (Bash 4.4), CHANGELOG.md Unreleased (Added/Changed), scripts/codemap.md aktualisiert und untereinander konsistent.

Rollen-Hoheit je Commit: mangels Shell nicht selbst pruefbar; diff deckt warden/orchestrator/governance/prover ab; durch Test-Gate-Validator per-Commit bestaetigt.

Must-Fix: keine.
Nice-to-have: gitleaks-Stufen 1/2 ohne .agents/**-Ausschluss (bewusst so spezifiziert und dokumentiert; moegliche False-Positives beim Vendorieren) - kein Merge-Blocker. Die zwei Doku-Praezisierungen (Link-Hook-Scope, Python-/uv-Begruendung) wurden in 6cbe2f0 und 91b87ed korrekt umgesetzt; beide Delta-Reviews PASS.

Finales Votum: PASS - Merge-Freigabe ja, vorbehaltlich gruener Gates (insbesondere Test-Gate/Validator zur Rollenhoheit je Commit).

---

author: chronicler
created: 2026-12-28T20:58:19Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-102: PASS fuer Worktree M13/task-102-skripte-hooks-github, Branch M13/task-102-skripte-hooks-github, HEAD 91b87ed. Das fruehere FAIL zu 6cbe2f0 ist behoben: Die Worktree-Meldung des Secret-Scans ist nun korrekt an die Verfuegbarkeit von Podman und Image gebunden.

Geprueft wurden CHANGELOG.md unter [Unreleased] (TASK-102-Eintraege und historische Hook-Nennung), docs/quality.md (Hook-Tabelle und Reihenfolge, Template-Auslassungen, doctor.sh, check-docs.sh und Secret-Scan), docs/workflow.md (Trailer, Hooks, Abschnitt 7 Warden-Schreibbereich, PR-Vorlage und Pointer), docs/security.md (Secret-Scan und Worktree-Fallback), README.md (Bash 4.4), der Abgleich mit AGENTS.md und scripts/codemap.md sowie .github/PULL_REQUEST_TEMPLATE.md (kein Verweis auf docs/nachweise/). Die Angaben stimmen mit den geprueften Hook- und Skriptdateien ueberein. Keine offenen Doku-Befunde.

---
<!-- COMMENTS:END -->
