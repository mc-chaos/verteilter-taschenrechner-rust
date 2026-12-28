---
id: TASK-101
title: 'Abgleich _tpl_Project: Doku-Dateien und Vorlagen nachziehen'
status: Done
assignee: []
created_date: '2026-12-28T12:22:46Z'
updated_date: '2026-12-28T14:13:26Z'
field_updated_at:
  content: '2026-12-28T14:13:26.080Z'
  status: '2026-12-28T14:13:26.080Z'
labels: []
dependencies: []
priority: high
type: docs
ordinal: 219000
workflow_history:
  - at: '2026-12-28T12:22:47Z'
    status: To Do
  - at: '2026-12-28T14:13:26Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Abgleich mit _tpl_Project (Stand 2026-12-28). Fehlende Doku-Dateien: docs/agents.md, docs/best-practices-code-dokumentation.md, docs/communication.md, docs/post-finish.md, docs/skills-review.md. Fehlende Vorlagen unter docs/templates/: analyse.md, backlog-config.yml, decision.md, epic.md, frage.md, meilensteine.md, meilenstein.md, planung.md, release.md, spike.md, story.md, task.md, votum.md. Vorlagen uebernehmen und projektspezifisch (Rust) anpassen, in docs/index.md verlinken.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Fehlende Doku-Dateien aus dem Template uebernommen oder begruendet ausgelassen
- [x] #2 docs/templates um die 13 fehlenden Vorlagen ergaenzt und an Rust angepasst
- [x] #3 docs/index.md verlinkt alle neuen Dateien; relative Links und Anker gueltig
- [x] #4 Doku-Gates gruen, CHANGELOG nachgezogen, Aenderung ueber Branch und PR
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T14:03:45Z

---

PASS; Test-Gate TASK-101 auf M13/task-101-tpl-abgleich-doku (HEAD 143d3b8, Basis cd7dc32) in sauberem Worktree (git status --porcelain leer). Rollen-Hoheit: 2853660 Role: backlog nur backlog/tasks/task-101..104; 143d3b8 Role: governance nur docs/ + CHANGELOG.md; keine Secrets. Pruefungen (alle Exit 0): scripts/cargo.sh fmt --all -- --check; scripts/cargo.sh clippy --workspace --all-targets -- -D warnings; scripts/cargo.sh test --workspace (summaries 0 failed); scripts/cargo.sh test --manifest-path tests/Cargo.toml (0 failed, 1 ignored); shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/*; yamllint .; bats tests/unit (199 ok, 0 not ok); scripts/doctor.sh (gesund); markdownlint AGENTS.md README.md CHANGELOG.md docs; python3 scripts/check-relative-links.py (494 Links, 0 gebrochen). TASK-101-Inhalt: 5 Doku-Dateien (docs/agents.md, best-practices-code-dokumentation.md, communication.md, post-finish.md, skills-review.md) und 13 Vorlagen unter docs/templates/ vorhanden; docs/index.md verlinkt alle 18; N2 in docs/quality.md (Pfad .githooks/hooks/pre-commit/010-prevent-main-commit und Sortierreihenfolge vor 010-quality-checks/020-hygiene) und N4 in docs/workflow.md (0 und 0, durch Tabulatorzeichen getrennt) korrekt; CHANGELOG-Eintrag unter Unreleased vorhanden. Template-Reste: nur beabsichtigte {{...}}-Platzhalter in docs/templates/*, keine TODO/_tpl_Project-Verweise. Logs /tmp/opencode/task101-validator-*.log.

---

author: validator
created: 2026-12-28T14:06:17Z

---

Nachtrag PASS zu HEAD 4765d46; Delta-Nachpruefung TASK-101 (Basis 143d3b8 -> 4765d46, Role: governance, nur docs/templates/meilenstein.md +1/-1: CLI-Beispiel jetzt mit Praefix "[Milestone] {{kennung}}: {{meilensteinziel}}"). git status --porcelain: nur Task-Datei 101 geaendert. Exits: markdownlint docs/templates/meilenstein.md = 0; markdownlint AGENTS.md README.md CHANGELOG.md docs = 0; python3 scripts/check-relative-links.py = 0 (494 Links, 0 gebrochen). Uebrige Dateien unveraendert, vorheriges PASS zu 143d3b8 gilt fort (Cargo/clippy/fmt/tests, bats, shellcheck, yamllint, doctor, markdownlint, Linkcheck gruen). Logs /tmp/opencode/task101-validator-delta-*.log.

---

author: paladin
created: 2026-12-28T14:07:09Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review TASK-101: PASS (finales Votum fuer HEAD 4765d46; Basis cd7dc32; Merge-Freigabe ja, vorbehaltlich gruener Gates; keine Must-Fix).

1) Vollstaendigkeit: alle 18 geforderten Dateien vorhanden: 5 neue Doku-Dateien docs/agents.md, docs/best-practices-code-dokumentation.md, docs/communication.md, docs/post-finish.md, docs/skills-review.md sowie 13 Vorlagen unter docs/templates/ (analyse.md, backlog-config.yml, decision.md, epic.md, frage.md, meilensteine.md, meilenstein.md, planung.md, release.md, spike.md, story.md, task.md, votum.md). docs/index.md verlinkt alle 5 neuen Docs (Z. 72-80) und alle 21 Vorlagen (Z. 99-119); alle relativen Links und Anker aufloesbar. {{...}}-Platzhalter nur in docs/templates/ (gewollt); keine _tpl_Project-/TODO-Reste in den Docs.

2) Projektbezug/Korrektheit: Rollen in docs/agents.md deckungsgleich mit AGENTS.md; Backlog-CLI-Optionen (--type, -d, -a @rolle, -p/--parent, --dep, --ref, --doc, --ac) belegt durch .agents/skills/project-manager-backlog/SKILL.md Z. 165-193 und Task-Frontmatter; Skriptpfade existieren; Hierarchie Epic->Story->Task->Subtask und Titelpraefixe stimmen mit docs/task-management.md ueberein; docs/templates/backlog-config.yml gueltiges YAML, konsistent mit backlog/config.yml; Querverweis skills-review.md:40 auf TASK-103 real.

3) N2/N4: docs/quality.md:141 nennt vollen Pfad .githooks/hooks/pre-commit/010-prevent-main-commit (Datei existiert) und Reihenfolge vor 010-quality-checks/020-hygiene; docs/workflow.md:38 "0 und 0 (durch ein Tabulatorzeichen getrennt)" wortgleich mit AGENTS.md.

4) CHANGELOG.md: Eintrag unter [Unreleased]/### Added (Z. 12-14), englisch, faktisch.

5) Rollen-Hoheit/Secrets: backlog-Commit 2853660 nur backlog/tasks/task-101..104; governance-Commit 143d3b8 nur docs/ + CHANGELOG.md; 4765d46 Role: governance nur docs/templates/meilenstein.md (+1/-1, Nice-to-Have [Milestone]-Praefix geschlossen, jetzt exakt wie docs/task-management.md:44). Keine Secrets im Diff.

Nice-to-Have aus dem Erst-Review (docs/templates/meilenstein.md:44 Praefix [Milestone]) mit Commit 4765d46 behoben; keine neue Abweichung. Keine Must-Fix-Befunde.

---

author: chronicler
created: 2026-12-28T14:08:10Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-101: PASS. docs/index.md verlinkt alle 5 neuen Dokumente (docs/agents.md, docs/best-practices-code-dokumentation.md, docs/communication.md, docs/post-finish.md, docs/skills-review.md) und alle 13 angeforderten Vorlagen unter docs/templates/; verlinkte Ziele und Anker manuell geprueft, alle aufloesbar. Angaben zu Tabulator-Sync (docs/workflow.md), Branch-Muster, Rollen (docs/agents.md), Gates und Backlog-CLI stimmen mit den massgeblichen Projektdokumenten (AGENTS.md, docs/task-management.md, docs/project-start.md, docs/principles.md) ueberein; Hook-Pfad und Ausfuehrungsreihenfolge (docs/quality.md: .githooks/hooks/pre-commit/010-prevent-main-commit vor 010-quality-checks/020-hygiene) stimmen mit Autohook und Hook-Dateien ueberein. Meilenstein-Vorlage (docs/templates/meilenstein.md) nutzt das festgelegte Praefix [Milestone] (wie docs/task-management.md:44); CHANGELOG-Eintrag steht unter [Unreleased]/### Added, faktisch und stilistisch passend. Suche fand keine _tpl_Project-Verweise oder TODO-Platzhalter ausserhalb von docs/templates/ (einziger TODO-Treffer ausserhalb ist ein bestehender Suchbegriff in docs/findings.md, keine offene Doku-Aufgabe). Hinweis: Markdownlint und automatischer Link-Check wurden von chronicler nicht ausgefuehrt (Validator hat markdownlint und check-relative-links.py mit Exit 0 belegt). Keine offenen Doku-Befunde.

---

author: judge
created: 2026-12-28T14:12:47Z

---

Judge TASK-101: PASS (mit Auflage). Geprüft auf M13/task-101-tpl-abgleich-doku (Basis cd7dc32, HEAD 4765d46); Arbeitsbaum sauber, nur lokale Änderung der Task-Datei 101 (erwartet: Votum-Kommentare).

AC #1 erfüllt: 5 neue Doku-Dateien vorhanden und belegt — docs/agents.md, docs/best-practices-code-dokumentation.md, docs/communication.md, docs/post-finish.md, docs/skills-review.md (git diff --name-status cd7dc32..HEAD = A je Datei; docs/agents.md:1-49, Rollen deckungsgleich mit AGENTS.md; skills-review.md:40 verweist auf TASK-103).

AC #2 erfüllt: alle 13 Vorlagen unter docs/templates/ vorhanden — analyse.md, backlog-config.yml, decision.md, epic.md, frage.md, meilensteine.md, meilenstein.md, planung.md, release.md, spike.md, story.md, task.md, votum.md (bestätigt; backlog-config.yml:1-4 gültiges YAML; meilenstein.md:44 CLI-Beispiel mit Präfix [Milestone], exakt wie docs/task-management.md:44; {{...}}-Platzhalter nur in Vorlagen gewollt).

AC #3 erfüllt: docs/index.md verlinkt alle 5 neuen Docs und alle 13 Vorlagen; Validator python3 scripts/check-relative-links.py = 494 Links, 0 gebrochen.

AC #4: Doku-Gates grün (validator PASS + Delta zu 4765d46, paladin Review PASS, chronicler Doku-Gate PASS); CHANGELOG unter [Unreleased]/### Added (CHANGELOG.md Z. 12-14); Branch M13/task-101-tpl-abgleich-doku vorhanden; Role-Trailer korrekt (2853660 backlog, 143d3b8 und 4765d46 governance). Keine Secrets im Diff.

Auflage (einzeln prüfbar): AC #4 nach PR/Merge/CI/Aufräumen belegen und im Task abhaken.

Empfehlung: nach Auflagen mergen.

---
<!-- COMMENTS:END -->
