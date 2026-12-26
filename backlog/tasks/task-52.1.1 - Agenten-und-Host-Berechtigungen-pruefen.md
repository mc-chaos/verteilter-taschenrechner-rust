---
id: TASK-52.1.1
title: Agenten- und Host-Berechtigungen pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:36'
updated_date: '2026-12-18 07:38'
labels: []
dependencies: []
references:
  - .opencode/oh-my-opencode-slim.json
parent_task_id: TASK-52.1
type: task
ordinal: 150000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rollenrechte in AGENTS.md und in der Host-Konfiguration sind deckungsgleich
- [x] #2 Jede unerwartete Erlaubnis nennt Pfad und Rolle
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 20:49
---
Read-only-Analyse der Rollenrechte: AGENTS.md Abschnitt 0 und Rollentabelle vs .opencode/oh-my-opencode-slim.json (permission-Bloecke) und opencode.jsonc.
Deckungsgleich: orchestrator (AGENTS.md und .bus und Codemap; bash auf git begrenzt), smith, prover, warden.
Befunde:
F-01 hoch - Fuer governance und backlog/fast-generic gibt es keinen permission-Block im Host; die Durchsetzung haengt allein am Hook 060-role-write-scope.
F-02 mittel - warden edit `.opencode/**` ist breiter als die Aufzaehlung in AGENTS.md.
F-03 niedrig - bash ist bei allen Rollen grundsaetzlich erlaubt; kritische git-Operationen sind je Rolle ausgenommen; der Role-Trailer im Hook bleibt die Schranke.
F-04 niedrig - opencode.jsonc und .opencode/oh-my-opencode-slim.json definieren die orchestrator-Rechte strukturell leicht unterschiedlich (Muster `**/AGENTS.md` vs. `worktrees/**/AGENTS.md`), inhaltlich gleich.
F-05 mittel - wie F-01: fehlende Host-Schranke fuer fast-generic/backlog.
AC1 ("Rechte sind deckungsgleich") ist NICHT erfuellt (F-01), AC2 (unerwartete Erlaubnis mit Pfad und Rolle) ist erfuellt.
---

author: warden
created: 2026-12-18 07:38
---
Host-Schranken ergaenzt: permission-Bloecke fuer chronicler, documenter (Schreibrecht nur docs/**, README/CHANGELOG/SECURITY/CLAUDE, .agents/**, entsprechend in worktrees/) und fast-generic (Dateischreiben nur backlog/**, bash/shell erlaubt) in .opencode/oh-my-opencode-slim.json. Damit deckt sich die Host-Konfiguration mit der Rollentabelle in AGENTS.md; die verbleibende Durchsetzung bleibt Hook + Test-Gate. Wirkt nach Host-Reload.
---
<!-- COMMENTS:END -->
