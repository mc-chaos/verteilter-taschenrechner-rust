---
id: TASK-104
title: 'Abgleich _tpl_Project: AGENTS.md-Regeln und Regeltexte ergaenzen'
status: Done
assignee: []
created_date: '2026-12-28T12:22:48Z'
updated_date: '2026-12-29T00:57:20Z'
field_updated_at:
  status: '2026-12-29T00:57:20.765Z'
  content: '2026-12-29T00:57:18.720Z'
labels: []
dependencies: []
priority: high
type: docs
ordinal: 222000
workflow_history:
  - at: '2026-12-28T12:22:48Z'
    status: To Do
  - at: '2026-12-29T00:20:03Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T00:44:43Z'
    checked: {ac: [1, 2, 3]}
  - at: '2026-12-29T00:57:20Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Im Template vorhandene Regeln fehlen in rust: Freigabe von Rollen- und Berechtigungserweiterungen vor der Umsetzung (docs/workflow.md Abschnitt 7), GitHub-Repo-Einrichtung (delete_branch_on_merge, Wiki aus, Beschreibung und Topics; docs/project-start.md), Skill-Review-Regel; docs/communication.md fehlt. Vorhanden: Spec vor Code, Council, Agent-Bus, Mensch-Assignee, Backlog-CLI-Recht, X-Forwarded-For, Klaerungspflicht. Fehlende Regeltexte uebernehmen und anpassen.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Fehlende Regeltexte ergaenzt oder abweichend begruendet dokumentiert
- [x] #2 AGENTS.md und betroffene docs/*-Dateien sind konsistent
- [x] #3 CHANGELOG aktualisiert; Doku-Gates gruen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: skeptic
created: 2026-12-29T00:34:04Z

---

(eingetragen durch fast-generic, da skeptic kein Shell/backlog hat) Devil-Gate TASK-104: GO-mit-Auflagen.

Der Plan ist inhaltlich tragfaehig und die Abgrenzung der 4 Kernluecken (Freigabe von Berechtigungserweiterungen, GitHub-Repo-Einstellungen, Skill-Review-Regel, docs/communication.md) korrekt. Kein Regelverstoss, keine Secrets, Ist-Zustand korrekt angesteuert (GitHub-Einstellungen per gh verifiziert).

Auflagen (umgesetzt): (A) Rollen-Split je Commit (governance- und orchestrator-Commit getrennt, Role-Trailer); (B) kein Anker-Link auf neue project-start-Ueberschrift, Dateilink verwenden; (C) Sitzungswurzel-Behauptung nicht uebernehmen, Eigenschranke/Selbsteskalation als Begruendung; (D) Skill-Review-Regel unbedingt wie docs/skills-review.md (jeder Skill, ausstehend=Nutzung erlaubt); (E) keine Aussage, dass Host-Permissions vollstaendig nur AGENTS.md/Codemap erlauben (stale .bus/**-Erlaubnis in opencode.jsonc nicht angefasst, Beobachtung fuer Folge-Task); (F) GitHub-Ist-Zustand ohne bruechige Required-Check-Zaehlung/Liste, per gh belegt (public, Branch Protection aktiv, delete_branch_on_merge=true, Wiki aus, Beschreibung+6 Topics); (G) Freigabe-Regel einmal verbindlich in AGENTS.md, workflow.md/quality.md nur Kurzverweis; (I) .tpl-reference vor Test-Gate entfernt.

Abweichungsdoku (J): kollidierend -> nicht uebernommen: "Never merges without a human" (widerspricht Projektworkflow), eigener Council-Befragungsablauf (Projekt nur Council-Voten), docs/nachweise/ (bewusst nicht vorhanden); ausserhalb der 4 Kernluecken -> nicht uebernommen: A5 Kontext-sparsam, A6 Rueckfragepflicht, A7/A8 Labels/Fragen-IDs, A15 Code-Stil, A20 Maintenance-Matrix, A14/A17/A18/A19. Die verbindliche Abweichungsbegruendung steht im Task-Kommentar des Orchestrators.

Hinweis Paladin/Test-Gate folgen; keine blockierenden Punkte.

---

author: orchestrator
created: 2026-12-29T00:34:16Z

---

Umsetzungs- und Abweichungsnotiz (Orchestrator): Umgesetzt sind die vier in TASK-104 genannten Luecken: (1) Vorab-Freigabe fuer Rollen-/Berechtigungserweiterungen (AGENTS.md neuer Unterabschnitt in Abschnitt 0, docs/workflow.md Abschnitt 7, docs/quality.md Kurzverweis), (2) GitHub-Repo-Einstellungen als Ist-Zustand vom 2026-12-29 in docs/project-start.md (oeffentlich, Branch Protection fuer main, delete_branch_on_merge, Wiki aus, Beschreibung und 6 Topics), (3) Skill-Review-Regel in AGENTS.md Abschnitt 3, (4) Bus-Verweis und bus_recv in AGENTS.md Abschnitt 4 und docs/communication.md. Die Aussage der Task-Beschreibung, docs/communication.md fehle, war veraltet: die Datei existierte bereits und wurde ergaenzt. Bewusst nicht uebernommen: kollidierend: Never merges without a human (widerspricht dem Projektworkflow mit Merge nach gruenen Gates), eigener Council-Befragungsablauf (Projekt kennt nur Council-Voten fuer Anfragen anderer Projekte; daher Freigabe nur durch Menschen) und docs/nachweise/ (bewusst nicht vorhanden); ausserhalb der vier Kernluecken: Kontext-sparsam-Regel, Rueckfragepflicht, Berichts- und Fragen-IDs, Code-Stil-Block, Meilenstein-Baseline-Pflicht, DoD-Zusatzpunkte, Maintenance-Matrix. Beobachtung fuer einen Folge-Task: opencode.jsonc erlaubt dem Orchestrator weiterhin edit/write/apply_patch auf .bus/**, obwohl AGENTS.md und Hook das nicht vorsehen; in TASK-104 nicht geaendert.

---

author: validator
created: 2026-12-29T00:36:31Z

---

Test-Gate TASK-104: PASS.

Geprueft im Worktree worktrees/M13/task-104-agents-regeln, Branch M13/task-104-agents-regeln, HEAD 1dac021 (Basis 9a2f9dc). Arbeitsbaum: nur Task-Datei backlog/tasks/task-104...md unstaged geaendert; kein .tpl-reference/.

Commits und Rollen-Schreibhoheit:
- bc0272a: Role: governance, Task: TASK-104; Dateien CHANGELOG.md, README.md, docs/communication.md, docs/project-start.md, docs/quality.md, docs/workflow.md (nur Governance-Pfade).
- 1dac021: Role: orchestrator, Task: TASK-104; Datei AGENTS.md (nur AGENTS.md).
Diff-Stat 9a2f9dc..HEAD: 7 Dateien, +107/-5 (AGENTS.md 47, docs/communication.md 28, docs/project-start.md 22, CHANGELOG.md 5, docs/workflow.md 5, docs/quality.md 4, README.md 1). Keine Quelldatei, kein Manifest, kein Skript, kein Test.

Checks (alle Exit 0):
- bash scripts/check-docs.sh --strict: OK, 459 Links/Anker gueltig, alle Top-Level-Dokumente im Index.
- bash scripts/check-markdownlint.sh: 0 Befunde (Baseline 0).
- python3 scripts/check-relative-links.py: 514 Links geprueft, 0 gebrochen.
- scripts/doctor.sh: Exit 0, Projektbasis gesund (Backlog 233 Task-Dateien, 93 Lockfile-Skills konsistent, cargo/cli Tools OK).
- bats tests/unit: Exit 0, 259 Tests (1..259), keine not ok.

Rust-Checks entfallen begruendet: Diff enthaelt ausschliesslich AGENTS.md, README.md, CHANGELOG.md und docs/*.md; keine Aenderung an src/, crates/, proto/, tests/, Cargo.toml/Cargo.lock oder anderen Manifesten. cargo fmt/clippy/test waeren von dieser Doku-Aenderung nicht betroffen.

Plausibilitaet (nur lesen): docs/project-start.md enthaelt GitHub-Repoeinstellungen (oeffentlich, main, Beschreibung, 6 Topics, Wiki aus, delete_branch_on_merge); AGENTS.md:126 'Aenderungen an Berechtigungen brauchen Freigabe'; AGENTS.md:467 'Skill-Review:'. Hinweis: AC-Checkboxen im Task noch offen (Judge/Orchestrator).

Logs: /tmp/opencode/task-104-logs/01-state.log .. 09-taskfile.log. Keine Dateiaenderungen ausser dem Task-Kommentar, kein Commit/Push.

---

author: paladin
created: 2026-12-29T00:39:43Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review-Gate TASK-104: PASS.

Die vier Kernluecken sind vollstaendig und konsistent umgesetzt: (1) Vorab-Freigabe AGENTS.md Z. 126 als verbindliche Regel, Kurzverweise docs/workflow.md Z. 157-160 und docs/quality.md Z. 159-161, Pflegereihenfolge Tabelle->Hook->Host-Berechtigungen einheitlich, keine Doppeldefinition; (2) GitHub-Repo-Einstellungen docs/project-start.md Z. 18-38 als Ist-Zustand 2026-12-29 (public, main, Beschreibung, 6 Topics, Wiki aus, delete_branch_on_merge, Branch Protection), AGENTS.md Z. 386 Dateilink ohne Anker; (3) Skill-Review AGENTS.md Z. 467-469 deckt sich mit docs/skills-review.md Z. 22-33 (jeder Skill, Hash-Wechsel -> neuer Review, ausstehend = Nutzung erlaubt), Verweis scripts/skills-review-check.sh existiert; (4) Bus/bus_recv AGENTS.md Z. 492-493 und docs/communication.md Z. 23-29 widerspruchsfrei. Referenzen AGENTS.md Z. 611-614 existieren und sind im Index verlinkt. Rollen-Schreibhoheit/Trailer je Commit korrekt (governance: 6 Governance-Pfade; orchestrator: nur AGENTS.md). Abweichungen sauber dokumentiert (.tpl-reference entfernt, communication.md existierte bereits). Keine Secrets, reine Governance-/Doku-Aenderung, kein Sicherheitsbefund.

Nice-to-have (nicht blockierend): vorbestehend, nicht durch TASK-104 eingefuehrt: AGENTS.md Abschnitt 0 Punkt 3 beschreibt die Orchestrator-Permissions als nur AGENTS.md/Codemap, obwohl opencode.jsonc weiterhin .bus/**-Schreibrecht traegt (Folge-Task-Beobachtung im Task vermerkt). AC-Checkboxen offen (Judge-Gate).

---

author: chronicler
created: 2026-12-29T00:40:42Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-104: FAIL.

Befund: AGENTS.md Z. 467-469 fordert fuer jeden Skill einen Hash aus skills-lock.json; docs/skills-review.md Z. 15-18 sieht aber ausdruecklich Eintraege ohne Lock-Eintrag oder berechneten Hash vor (`—`). Die Regel in AGENTS.md muss klarstellen, dass der Hash nur angegeben wird, sofern vorhanden. Korrektur liegt ausserhalb der Schreibhoheit von chronicler (Rolle orchestrator).

CHANGELOG.md dokumentiert TASK-104 passend unter [Unreleased]; README konsistent. docs/agents.md und docs/skills-review.md stimmen, keine Aenderung noetig. Link-/Markdown-Pruefungen laut Task-Kontext erfolgreich, von chronicler nicht erneut ausgefuehrt.

---

author: validator
created: 2026-12-29T00:42:49Z

---

Delta-Revalidierung Test-Gate TASK-104 nach 02968c7: PASS.

Bezug: Worktree M13/task-104-agents-regeln, Branch M13/task-104-agents-regeln, Basis 9a2f9dc, HEAD 02968c7 (docs(agents): clarify skill review hash wording). Arbeitsbaum nur Task-Datei unstaged geaendert.

Rollen-Schreibhoheit Delta: 02968c7 enthaelt nur AGENTS.md, Trailer Role: orchestrator und Task: TASK-104 vorhanden. Keine weiteren Dateien. Diff 9a2f9dc..HEAD unveraendert 7 Dateien, +107/-5 (AGENTS.md, CHANGELOG.md, README.md, docs/communication.md, docs/project-start.md, docs/quality.md, docs/workflow.md); keine Quelldatei/Manifest.

Checks (alle Exit 0):
- bash scripts/check-docs.sh --strict: OK, 459 Links/Anker gueltig.
- bash scripts/check-markdownlint.sh: 0 Befunde (Baseline 0).
- python3 scripts/check-relative-links.py: 514 geprueft, 0 gebrochen.
- scripts/doctor.sh: Exit 0, Projektbasis gesund.
- bats tests/unit: Exit 0, 259 Tests (1..259), kein not ok.

Rust-Checks entfallen weiterhin begruendet: Diff enthaelt nur Markdown-Doku (AGENTS.md/README/CHANGELOG/docs/*.md), keine Quelldatei/Manifest.

Logs: /tmp/opencode/task-104-delta-logs/01-state.log .. 06-bats-unit.log. Keine Dateiaenderung ausser Task-Kommentar, kein Commit/Push.

---

author: chronicler
created: 2026-12-29T00:43:01Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-104 (erneut, nach Commit 02968c7): PASS.

Der Skill-Review-Bullet in AGENTS.md verlangt einen Registereintrag fuer jeden Skill und den Hash nur fuer gepinnte Skills; das passt zu docs/skills-review.md, das Skills ohne Lock-Eintrag oder berechneten Hash mit `—` ausweist. Das Pruefskript scripts/skills-review-check.sh ist vorhanden. Geaenderte Dateien: keine. Frueherer Befund damit erledigt.

---

author: judge
created: 2026-12-29T00:44:23Z

---

Judge-Gate TASK-104: pass.

Pruefbezug: Worktree worktrees/M13/task-104-agents-regeln, Branch M13/task-104-agents-regeln, Basis 9a2f9dc, HEAD 02968c7. Arbeitsbaum nur die Task-Datei unstaged geaendert (git status --porcelain); kein Commit/Push.

AC #1 — Fehlende Regeltexte ergaenzt oder abweichend begruendet dokumentiert: ERFUELLT.
- Vorab-Freigabe Rollen-/Berechtigungserweiterungen: AGENTS.md Unterabschnitt "Aenderungen an Berechtigungen brauchen Freigabe" (~Z. 126-151), Kurzverweis docs/workflow.md Z. 157-160 und docs/quality.md Z. 159-161.
- GitHub-Repo-Einstellungen: docs/project-start.md Abschnitt "GitHub-Repoeinstellungen" Z. 16-37 (Ist-Zustand 2026-12-29, per gh belegt).
- Skill-Review-Regel: AGENTS.md Z. 467-472; Verweis auf scripts/skills-review-check.sh (vorhanden).
- Bus/bus_recv: AGENTS.md Z. 491-494 und docs/communication.md Z. 23-29.
- Abweichungen sauber begruendet im Orchestrator-Kommentar (#2): kollidierend (Never merges without a human, eigener Council-Befragungsablauf, docs/nachweise/) und ausserhalb der vier Kernluecken (Kontext-sparsam, Rueckfragepflicht, Labels/Fragen-IDs, Code-Stil, u. a.).

AC #2 — AGENTS.md und betroffene docs/* konsistent: ERFUELLT.
- Freigabe-Regel einmal verbindlich in AGENTS.md; workflow.md/quality.md nur Kurzverweis (Auflage G erfuellt).
- Skill-Review-Bullet deckt sich mit docs/skills-review.md Z. 15-18: Hash nur "fuer gepinnte Skills", Status "ausstehend" erlaubt Nutzung; chronicler-Befund durch 02968c7 erledigt.
- GitHub-Verweis AGENTS.md Z. 386 als Dateilink ohne Anker (Auflage B).
- Keine "Sitzungswurzel"-Behauptung; Begruendung als Selbsterweiterungs-Risiko (Auflage C).
- Referenzen AGENTS.md Z. 608-614 verlinkt; alle in docs/index.md enthalten.
- Keine Aussage, Host-Permissions seien vollstaendig auf AGENTS.md/Codemap beschraenkt; stale .bus/**-Erlaubnis als Folge-Task vermerkt (Auflage E).

AC #3 — CHANGELOG aktualisiert; Doku-Gates gruen: ERFUELLT.
- CHANGELOG.md: Eintrag TASK-104 unter [Unreleased] -> Added.
- Doku-Gate: chronicler erst FAIL, nach 02968c7 PASS.
- Test-Gate: validator PASS; Delta-Revalidierung nach 02968c7 PASS (check-docs 459, markdownlint 0, relative-links 514/0, doctor 0, bats 259/259; Rust-Checks begruendet entfallen).

Auflagen skeptic A-I stichprobenartig geprueft und umgesetzt: Rollen-Split je Commit (bc0272a governance; 1dac021 und 02968c7 orchestrator, nur AGENTS.md); kein Anker-Link; keine Sitzungswurzel-Behauptung; Skill-Regel unbedingt; keine Host-Permission-Vollstaendigkeitsbehauptung; GitHub-Ist-Zustand per gh; Freigabe-Regel einmal + Kurzverweise; kein .tpl-reference/ im Arbeitsbaum.

Keine Secrets im Diff (nur AGENTS.md/docs/README/CHANGELOG); keine neuen TODO. Kein Integrations-AC vorhanden: Merge/Sync/Cleanup/Done folgen nach gruenen Gates gemaess DoD.

Verdict: pass.

---

author: orchestrator
created: 2026-12-29T00:57:18Z

---

Integrationsbeleg (Orchestrator): PR #62 gemergt (https://github.com/mc-chaos/verteilter-taschenrechner-rust/pull/62), Merge-Commit 7c137cc (2026-12-29T00:56:32Z); CI 19/19 pass, 0 offene Review-Threads; main sync 0 0; Worktree/Branch M13/task-104-agents-regeln aufgeraeumt; AC #1-#3 im Feature-Branch abgehakt und gemergt. Gates: Devil (skeptic) GO-mit-Auflagen (umgesetzt), Test PASS (validator inkl. Delta-Revalidierung nach 02968c7), Review PASS (paladin), Doku-Gate erst FAIL (Skill-Review-Hash-Formulierung), nach Korrektur 02968c7 PASS (chronicler), Judge PASS. Geaenderte Dateien: AGENTS.md, CHANGELOG.md, README.md, docs/communication.md, docs/project-start.md, docs/quality.md, docs/workflow.md. Nicht uebernommene Template-Regeln in der Umsetzungs- und Abweichungsnotiz begruendet; Beobachtung opencode.jsonc .bus/**-Permission als Folge-Task.

---
<!-- COMMENTS:END -->
