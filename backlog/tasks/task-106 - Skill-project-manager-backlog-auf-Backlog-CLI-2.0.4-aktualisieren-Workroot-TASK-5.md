---
id: TASK-106
title: >-
  Skill project-manager-backlog auf Backlog-CLI 2.0.4 aktualisieren (Workroot
  TASK-5)
status: In Progress
assignee: []
created_date: '2026-12-28T21:39:05Z'
updated_date: '2026-12-28T21:49:30Z'
field_updated_at:
  status: '2026-12-28T21:39:10.520Z'
  content: '2026-12-28T21:49:30.988Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 224000
workflow_history:
  - at: '2026-12-28T21:39:06Z'
    status: To Do
  - at: '2026-12-28T21:39:10Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich des Skills .agents/skills/project-manager-backlog/SKILL.md mit _tpl_Project main ee06eb6 (Commit 1613084 - Backlog-CLI 2.0.4). Template-Datei read-only uebernehmen; Wrapper-Abschnitt scripts/backlog.sh pruefen und erhalten; projektspezifische Zusaetze und skills-lock.json pruefen; CHANGELOG im Abschnitt Unreleased aktualisieren; Gates/PR/CI/Merge/Sync 0 0/Cleanup/Done.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SKILL.md aus _tpl_Project ee06eb6 read-only uebernommen und Wrapper-Abschnitt scripts/backlog.sh erhalten
- [ ] #2 Projektspezifische Zusaetze und skills-lock.json geprueft und Abweichungen dokumentiert
- [ ] #3 CHANGELOG.md im Abschnitt Unreleased aktualisiert
- [ ] #4 Gates gruen und PR gemergt sowie Sync 0 0 und Worktree/Branch aufgeraeumt und Task Done
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: orchestrator
created: 2026-12-28T21:42:12Z

---

Abgleichsentscheidungen (Orchestrator): Template-SKILL.md aus _tpl_Project ee06eb6 (Commit 1613084, Backlog-CLI 2.0.4) 1:1 uebernommen; Wrapper-Abschnitt projektbezogen korrigiert, da scripts/backlog.sh in der Git-Wurzel des aktuellen Checkouts arbeitet (nicht Haupt-Checkout) und Backlog-Aenderungen gemaess AGENTS.md ueber Worktree/Branch mit Role: backlog committet werden. Git-/DoD-/Regel-Verweise aus altem Skill uebernommen (docs/principles.md, docs/task-management.md, docs/workflow.md, Komma-Regel --ac, TDD, Deutsch/Englisch). skills-lock.json nicht geaendert (warden-Scope): Abweichung license unbekannt vs Template MIT und computedHash null dokumentiert; Lizenzangabe ohne Beleg nicht geaendert. CHANGELOG-Eintrag in [Unreleased]. Reload-Gate: keine opencode.jsonc-Aenderung in diesem Task.

---

author: validator
created: 2026-12-28T21:47:20Z

---

Test-Gate PASS 0414465 (Validator, Worktree M13/task-106-skill-backlog-2-0-4, Basis be63470). Rollen-Hoheit: 3b19899 Role: backlog -> backlog/task-106 (OK); 7bdd861 Role: governance -> .agents/skills/project-manager-backlog/SKILL.md, CHANGELOG.md (OK); 0414465 Role: backlog -> backlog/task-106 (OK); alle mit Task: TASK-106. Diff be63470..0414465 nur diese 3 Dateien. Checks (cwd Worktree): bash scripts/check-docs.sh --strict Exit 0 (449 Links/Anker OK); scripts/check-markdownlint.sh Exit 0 (0 Befunde, Baseline 0; backlog/ und .agents/ per Skript ausgenommen); python3 scripts/check-relative-links.py Exit 0 (496 Links, 0 gebrochen); scripts/doctor.sh Exit 0; bats tests/unit: Erstlauf 244/245 (flaky Timeout in stack_up.bats Test 182, Einzellauf und Wiederholung 245/245 ok, kein Bezug zur Doku-Aenderung). git diff --check Exit 0. Keine Secrets, keine Konfliktmarker/TODOs im Diff. Reine Governance-Doku ohne neue Logik: TDD/Tests nicht gefordert, keine Testdatei erwartet/geaendert. Hinweis: direkter markdownlint auf .agents/skills/project-manager-backlog/SKILL.md meldet 3 Stilbefunde (MD013/MD041), .agents/ ist vom Projekt-Lint ausgeschlossen. Untracked .tpl-reference/ ignoriert.

---

author: paladin
created: 2026-12-28T21:47:50Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review-Votum TASK-106 - PASS. Merge-Freigabe erteilt (keine Must-Fix-Befunde).

1. Template-Uebernahme (SKILL.md neu vs. .tpl-reference/project-manager-backlog/SKILL.md): Vollstaendig bestaetigt. Der neue Skill (605 Zeilen) ist eine inhaltliche 1:1-Uebernahme des 578-zeiligen Templates inkl. aller CLI-2.0.4-Abschnitte und Befehle (Finden/Lesen task list/search/statistics/flow --json; Task-Erstellung --ac/--dep/-p/--milestone/--dod/--ref/--doc/--decision; Task-Ausfuehrung --plan/--append-plan/--append-notes/--add-modified-file/--comment/--comment-author; Finalisierung --check-ac/--check-dod/--final-summary/--force; Records/Lifecycle doc/decision/draft/milestone/promote/demote/--project/supersede/archive/restore/delete/doc exclude --undo/doc adopt; Git-Integration-Anatomie; Task anatomy at a glance). Keine erfundenen Befehle/Flags erkennbar. Abweichungen gegenueber Template korrekt begruendet: Frontmatter description "follow project guidelines"; Wrapper-Abschnitt Z. 14-33 neu; Git-Integration Z. 543-554 mit Projektkonventionen (Role: backlog, Task-/Merge-Trailer, PR); neue Sektion "Projektregeln fuer Tasks" Z. 556-575.

2. Wrapper-Abschnitt vs. scripts/backlog.sh und AGENTS.md: korrekt. scripts/backlog.sh nutzt root="$(git rev-parse --show-toplevel)", cd "$root", exec backlog "$@" (Z. 20-24). Neuer Text (Z. 16-24) beschreibt: Wrapper fuehrt CLI in der Git-Wurzel des aktuellen Checkouts aus (im Worktree dessen Wurzel, nicht Haupt-Checkout) und reicht Argumente unveraendert durch. Die Template-Fehlbehauptung (Wrapper wechselt in den Haupt-Checkout) ist entfernt. Aussage zu Feature-Branch, Role: backlog, Gates und PR deckt sich mit AGENTS.md.

3. Weitere Projektbezuege korrekt: Branch-Muster, Merge-/Task-Trailer und main-Schutz, Worktree-Pfad mit gueltigem Anker, TDD, Kommas-Regel --ac, Deutsch/Englisch, Verweise docs/principles.md/docs/task-management.md/docs/workflow.md.

4. Sicherheit/Rollen: keine Secrets in geaenderten Dateien; Rollen-Hoheit plausibel (7bdd861 governance fuer .agents/ + CHANGELOG.md; 3b19899/0414465 backlog fuer Task-Datei); skills-lock.json unveraendert, Abweichung vs. Template (license "unbekannt" vs. MIT, computedHash null, commit null) im Task-Kommentar begruendet.

5. CHANGELOG: [Unreleased] -> Changed, deutsch, Keep a Changelog, TASK-106, juengste Aenderung zuerst.

Must-Fix: keine. Nice-to-have (kein Merge-Blocker): (1) skills-lock.json-Lizenz "unbekannt" vs. MIT - Folge-Task fuer warden fuer Lizenzattribution empfohlen; (2) Conditional-Template-Reste zu Groma-Projekten (Z. 88-90, 158) harmlos; (3) .tpl-reference/ nicht in .gitignore - explizite Zeile waere sauberer; (4) Task-Kommentar "1:1 uebernommen" trotz bewusster Abweichungen rein redaktionell.

Ergebnis: Template-Inhalt korrekt und vollstaendig uebernommen, Wrapper-Abschnitt technisch korrekt korrigiert, alle Projektbezuege stimmig, Rollen-Hoheit plausibel, keine Secrets, CHANGELOG korrekt. Merge freigegeben.

---

author: judge
created: 2026-12-28T21:49:30Z

---

Judge-Votum TASK-106 - fail-mit-Auflagen (Freigabe fuer AC #1-#3; Integration und Doku-Gate als Auflagen offen).

Pruefung gegen AC und Nachweise (Worktree M13/task-106-skill-backlog-2-0-4, Basis be63470, HEAD 0414465):

#1 SKILL.md 1:1 aus _tpl_Project ee06eb6 uebernommen, Wrapper-Abschnitt erhalten - ERFUELLT. Neues SKILL.md (605 Z.) ist inhaltliche 1:1-Uebernahme des Templates .tpl-reference/project-manager-backlog/SKILL.md (578 Z., unverzendert gelesen); Abweichungen nur: Wrapper-Abschnitt Z. 14-33, Git-Integration Z. 543-554, neue Sektion "Projektregeln fuer Tasks" Z. 556-575. Wrapper-Abschnitt deckt sich mit scripts/backlog.sh Z. 20-21 (root="$(git rev-parse --show-toplevel)"; cd "$root") - Wrapper laeuft in der Git-Wurzel des aktuellen Checkouts (Worktree), nicht Haupt-Checkout; Template-Fehler "wechselt in Haupt-Checkout" korrekt entfernt. Beleg: Vergleich beider Dateien, scripts/backlog.sh:20-21.

#2 Projektspezifische Zusaetze und skills-lock.json geprueft, Abweichungen dokumentiert - ERFUELLT. skills-lock.json unveraendert: git diff be63470..0414465 -- skills-lock.json leer (kein Output). Abweichungen im Orchestrator-Kommentar dokumentiert (license "unbekannt" vs Template MIT, computedHash null, warden-Scope, Lizenzattribution als Folge-Task empfohlen durch paladin).

#3 CHANGELOG.md [Unreleased] aktualisiert - ERFUELLT. Eintrag unter "### Changed" (deutsch, Keep a Changelog, TASK-106, juengste Aenderung zuerst), CHANGELOG.md:251-253.

#4 Gates gruen, PR gemergt, Sync 0 0, Cleanup, Done - OFFEN (Integrationsschritt nach Judge). Test-Gate validator PASS (0414465), Review paladin PASS liegen vor; Judge ist dieses Votum. PR/Merge/Sync/Cleanup/Done folgen erst nach Judge.

Gate-Status: Test PASS, Review PASS, Judge dieses Votum; Doku-Gate (chronicler) laeuft parallel und hat noch kein Votum in der Task-Datei hinterlassen.

Rollen-Hoheit je Commit ok: 3b19899 Role: backlog -> backlog/task-106; 7bdd861 Role: governance -> .agents/.../SKILL.md + CHANGELOG.md; 0414465 Role: backlog -> backlog/task-106 (jeweils Task: TASK-106). Diff-Umfang be63470..0414465 = nur diese 3 Dateien (name-status verifiziert). git diff --check Exit 0; keine TODO/FIXME/Konfliktmarker/Secrets im Diff.

Auflagen (einzeln pruefbar, vor Merge zu erfuellen):
A1) Doku-Gate (chronicler) gruen und als Kommentar im Task vermerken; Doku-Nachtraege (CHANGELOG/README/docs) falls noetig vor Merge.
A2) Task-Datei committen (Role: backlog, Task: TASK-106).
A3) Push/PR/CI gruen, Merge --no-ff mit Trailern (Role: <rolle>, Task: TASK-106).
A4) Sync 0 0 (git rev-list --left-right --count origin/main...main = 0 0).
A5) Worktree/Branch aufraeumen und Task auf Done setzen.

Keine blockierenden Befunde gegen AC #1-#3.

---
<!-- COMMENTS:END -->
