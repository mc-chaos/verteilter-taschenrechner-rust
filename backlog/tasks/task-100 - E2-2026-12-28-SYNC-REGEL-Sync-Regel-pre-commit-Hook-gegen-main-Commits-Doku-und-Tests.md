---
id: TASK-100
title: >-
  E2-2026-12-28-SYNC-REGEL: Sync-Regel, pre-commit-Hook gegen main-Commits, Doku
  und Tests
status: Done
assignee: []
created_date: '2026-12-28T12:04:22Z'
updated_date: '2026-12-28T12:30:30Z'
field_updated_at:
  content: '2026-12-28T12:30:30.042Z'
  status: '2026-12-28T12:30:30.042Z'
labels: []
dependencies: []
priority: high
type: enhancement
ordinal: 219000
workflow_history:
  - at: '2026-12-28T12:04:23Z'
    status: To Do
  - at: '2026-12-28T12:30:30Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ticket E2-2026-12-28-SYNC-REGEL (Entscheidungen des Menschen 2026-12-28): (1) Lokaler main wird regelmaessig mit origin/main synchronisiert, spaetestens zum Abschluss eines Epics/Meilensteins; Pflicht-Pruefpunkt vor Start eines neuen Meilensteins: git fetch origin && git rev-list --left-right --count origin/main...main muss 0<tab>0 liefern, sonst zuerst synchronisieren (Branch + PR, danach lokal git pull --ff-only origin main). Die Regel "Push ist ein Aussenwirken - ohne Freigabe des Menschen passiert er nicht" ist gestrichen; Push ist Teil des normalen Workflows, direkte Pushes auf main bleiben verboten (Branch-Protection + pre-push/010-prevent-main-push). (2) Neuer pre-commit-Hook unter .githooks/hooks/pre-commit/, der direkte Commits auf main ablehnt; Merge-Commits aus git merge muessen erlaubt bleiben (z. B. ueber .git/MERGE_HEAD); bats-Test, Doku/CHANGELOG; pre-push-Schutz unveraendert. (3) Sync-Status jetzt: 0/0 bereits bestaetigt. Einarbeiten in AGENTS.md Abschnitt 1 und docs/workflow.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 pre-commit-Hook unter .githooks/hooks/pre-commit/ lehnt direkte Commits auf main ab und erlaubt Merge-Commits (MERGE_HEAD); pre-push-Schutz unveraendert
- [x] #2 bats-Test deckt ab: direkter Commit auf main abgelehnt, Merge-Commit auf main erlaubt, Commit auf Feature-Branch erlaubt
- [x] #3 AGENTS.md Abschnitt 1 und docs/workflow.md beschreiben Sync-Regel/Pflicht-Pruefpunkt (0 0 vor neuem Meilenstein) und gestrichene Push-Freigabe (Push normaler Workflow; direkte main-Pushes verboten)
- [x] #4 CHANGELOG.md aktualisiert
- [x] #5 Alle Gates gruen, PR gemergt, Worktree/Branch aufgeraeumt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T12:21:37Z

---

PASS (validator, cwd worktrees/M13/task-100-sync-regel-hook, HEAD 616cd57, Basis 2835e8f).

Diff/Rollen: 4 Commits, nur Rollen-Dateien: 4e8687d prover tests/unit/prevent_main_commit.bats; 3e11a49 warden .githooks/hooks/pre-commit/010-prevent-main-commit (100755); a4d5642 governance CHANGELOG.md + docs/{SPECS,project-start,quality,security,workflow}.md; 616cd57 orchestrator AGENTS.md. Keine unerwarteten Aenderungen. Status vor/nach: nur untracked Task-Datei.

Pflichtpruefungen (alle cwd Worktree):
- scripts/cargo.sh fmt --all -- --check: EXIT 0
- scripts/cargo.sh clippy --workspace --all-targets -- -D warnings: EXIT 0
- scripts/cargo.sh test --workspace: EXIT 0
- scripts/cargo.sh test --manifest-path tests/Cargo.toml: EXIT 0
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*: EXIT 0
- yamllint .: EXIT 0
- bats tests/unit: 1. Lauf EXIT 1 (1/195 not ok: db_migrations.bats:258 start_pg, PostgreSQL-Container Permission denied auf /var/lib/postgresql/data, Umgebungsfehler); Wiederholung EXIT 0, 195/195 ok
- scripts/doctor.sh: EXIT 0
- markdownlint AGENTS.md README.md CHANGELOG.md docs: EXIT 0
- python3 scripts/check-relative-links.py: EXIT 0

TASK-100 spezifisch:
- bats tests/unit/prevent_main_commit.bats: EXIT 0, 4/4 ok ((d) Hook ausfuehrbar/nicht vakuum, (a) direkter main-Commit abgelehnt ohne Commit, (b) Merge-Commit via MERGE_HEAD erlaubt, (c) Feature-Branch erlaubt)
- git ls-files -s .githooks/hooks/pre-commit/010-prevent-main-commit: 100755; .githooks/hooks/pre-push/010-prevent-main-push: 100755, beide Pfade existieren und sind ausfuehrbar
- autohook-Discovery: .githooks/autohook.sh iteriert ueber .githooks/hooks/*/, nimmt pre-commit/010-prevent-main-commit ohne Skript-Update auf

Logs: /tmp/opencode/task100-validator-*.log (u. a. bats-unit.log, bats-unit-retry.log, bats-specific.log). Keine Aenderungen/Commits/Pushes durch Validator ausser diesem Kommentar.

---

author: paladin
created: 2026-12-28T12:22:07Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat)
Review TASK-100: PASS (Merge-Freigabe ja, vorbehaltlich gruener Gates; keine Must-Fix).
1) Hook .githooks/hooks/pre-commit/010-prevent-main-commit: lehnt direkte Commits auf main ab (git symbolic-ref --quiet --short HEAD || true, Exit 1, deutsche stderr-Meldung); Merge-Ausnahme via MERGE_HEAD aus git rev-parse --git-path MERGE_HEAD (worktree-faehig, fail-closed bei fehlender Datei); Feature-Branch/detached HEAD erlaubt; set -euo pipefail, Pflicht-Header, alle Variablen gequotet; autohook.sh-Discovery iteriert hook_dir/* und fuehrt -x-Skripte aus (keine Aenderung noetig); Ausfuehrbarkeit durch doctor.sh und Test (a) erzwungen.
2) bats tests/unit/prevent_main_commit.bats: echte git-Commits in Wegwerf-Repos unter tmp/, mktemp+teardown; (a) main abgelehnt + HEAD unveraendert + Datei bleibt gestagt + deutsche Meldung; (b) Merge-Commit mit MERGE_HEAD erlaubt, zwei Eltern; (c) Feature-Branch erlaubt; (d) Nicht-Vakuum-Pruefung. Keine Secrets.
3) Doku/AGENTS/CHANGELOG: Sync-Regel (git fetch origin + git rev-list --left-right --count origin/main...main = 0/0, sonst Branch+PR, git pull --ff-only origin main) stimmt in AGENTS.md:344-351 und docs/workflow.md:29-43 ueberein; gestrichene Push-Freigabe konsistent (AGENTS.md:340-341, docs/workflow.md:50-52), keine Alt-Regel mehr in Doku/AGENTS; Hook ueberall mit Merge-Ausnahme beschrieben (AGENTS.md:353-354, docs/workflow.md:125-127, docs/security.md:184-186, docs/SPECS.md:734-738, docs/quality.md:143); CHANGELOG-Eintrag unter Unreleased/Changed faktisch korrekt; Doku beschreibt Ist-Zustand (Hook existiert im selben Branch; pre-push-Hook unveraendert).
4) Rollen-Hoheit: 4e8687d prover->tests/unit; 3e11a49 warden->.githooks; a4d5642 governance->CHANGELOG+docs; 616cd57 orchestrator->AGENTS.md. Keine Secrets.
Nice-to-have (keine Must-Fix): N1 doppelte 010--Nummerierung im pre-commit-Verzeichnis (010-prevent-main-commit + 010-quality-checks; eindeutige Namen, Guard laeuft zuerst); N2 docs/quality.md:143 nennt den neuen Hook ohne Pfad und listet ihn nach 020-hygiene; N3 bats-Fixture-Wrapper fuehrt alle pre-commit-Hooks aus (koppelt an 010-quality-checks/020-hygiene); N4 docs/workflow.md:38 schreibt "0 0" statt Tabulator wie AGENTS.md.

---

author: chronicler
created: 2026-12-28T12:23:03Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-100: PASS. AGENTS.md Abschnitt 1 stimmt in den wesentlichen Punkten mit der Dokumentation ueberein: origin und upstream zeigen auf dasselbe Repo, Feature-Branch-Pushes gehoeren zum normalen Workflow, der 0/0-Pruefpunkt gilt vor neuen Meilensteinen, direkte main-Commits sowie -Pushes bleiben gesperrt. docs/workflow.md enthaelt die Sync-Befehle und beschreibt die Merge-Ausnahme des pre-commit-Hooks. docs/quality.md, docs/SPECS.md, docs/security.md und docs/project-start.md widersprechen dem nicht. Hooks .githooks/hooks/pre-commit/010-prevent-main-commit und .githooks/hooks/pre-push/010-prevent-main-push vorhanden; pre-commit-Code entspricht der Doku; tests/unit/prevent_main_commit.bats enthaelt Pruefung auf ausfuehrbaren Hook. Ausfuehrungsbit und unveraenderter Zustand des pre-push-Hooks mit Lesewerkzeugen nicht unabhaengig verifizierbar (Validator bestaetigte 100755). CHANGELOG Unreleased/Changed sachlich und stilistisch passend. Review-Hinweise N2 (docs/quality.md:143 Pfad/Reihenfolge) und N4 (Tabulator statt Leerzeichen fuer 0 0 in docs/workflow.md:38) sind Nice-to-haves, keine Must-Fixes. Verbliebene "Freigabe"-Treffer in AGENTS.md/docs betreffen andere Freigaben, nicht Pushes.

---

author: judge
created: 2026-12-28T12:26:30Z

---

Judge TASK-100: PASS (mit Auflage: AC #5 nach Merge/CI/Aufraeumen belegen und abhaken).

Geprueft (cwd worktrees/M13/task-100-sync-regel-hook, HEAD 616cd57, Basis 2835e8f):

AC #1: pre-commit-Hook .githooks/hooks/pre-commit/010-prevent-main-commit existiert, Modus 100755 (git ls-files -s). Inhalt: branch main + fehlendes MERGE_HEAD -> Exit 1 mit deutscher stderr-Meldung; Merge-Commit via git rev-parse --git-path MERGE_HEAD erlaubt (worktree-faehig); Feature-Branch/detached HEAD -> Exit 0. pre-push-Schutz unveraendert: git diff 2835e8f..HEAD -- .githooks/hooks/pre-push/ ist leer.

AC #2: tests/unit/prevent_main_commit.bats deckt (a) direkter main-Commit abgelehnt inkl. HEAD unveraendert + Datei gestagt + deutsche Meldung, (b) Merge-Commit auf main mit MERGE_HEAD erlaubt (zwei Eltern), (c) Feature-Branch erlaubt, (d) Nicht-Vakuum (ausfuehrbarer Hook vorhanden). Validator: bats tests/unit/prevent_main_commit.bats EXIT 0, 4/4 ok.

AC #3: AGENTS.md Abschnitt 1 (Diff 616cd57) und docs/workflow.md (Diff a4d5642) beschreiben Sync-Regel (git fetch origin + git rev-list --left-right --count origin/main...main = 0/0, sonst Branch+PR dann git pull --ff-only origin main), Pflicht-Pruefpunkt vor neuem Meilenstein, und gestrichene Push-Freigabe (Push Teil des normalen Workflows, direkte main-Pushes verboten). Beide Dateien stimmen ueberein.

AC #4: CHANGELOG.md Eintrag unter [Unreleased]/### Changed vorhanden und sachlich korrekt.

AC #5: Test-Gate (validator PASS), Review (paladin PASS, Nice-to-haves N1-N4 sind keine Must-Fixes), Doku-Gate (chronicler PASS) liegen vor. Merge/PR/CI/Aufraeumen stehen noch aus und erfolgen nach Judge; daher Auflage: AC #5 nach Merge/CI/Aufraeumen belegen und abhaken.

Rollen-Hoheit je Commit korrekt: 4e8687d Role:prover -> tests/unit; 3e11a49 Role:warden -> .githooks; a4d5642 Role:governance -> CHANGELOG.md + docs/*; 616cd57 Role:orchestrator -> AGENTS.md. Keine unerwarteten Aenderungen. Keine Secrets.

---
<!-- COMMENTS:END -->
