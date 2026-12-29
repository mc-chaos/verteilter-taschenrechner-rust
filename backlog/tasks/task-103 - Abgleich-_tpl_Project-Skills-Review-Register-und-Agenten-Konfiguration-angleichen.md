---
id: TASK-103
title: >-
  Abgleich _tpl_Project: Skills, Review-Register und Agenten-Konfiguration
  angleichen
status: Done
assignee: []
created_date: '2026-12-28T12:22:47Z'
updated_date: '2026-12-29T00:05:30Z'
field_updated_at:
  content: '2026-12-29T00:05:28.135Z'
  status: '2026-12-29T00:05:30.181Z'
labels: []
dependencies: []
priority: high
type: chore
ordinal: 221000
workflow_history:
  - at: '2026-12-28T12:22:48Z'
    status: To Do
  - at: '2026-12-28T23:52:15Z'
    checked: {ac: [1, 2, 3, 4]}
  - at: '2026-12-29T00:05:30Z'
    from: To Do
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In .agents/skills fehlen 28 der 74 Template-Skills: agent-bus, architecture-blueprint-generator, audit-integrity, bash-linux, bash-scripting, breakdown-epic-pm, breakdown-feature-prd, breakdown-test, ci-cd-security, codeql, create-architectural-decision-record, create-implementation-plan, dependabot, editorconfig, fedora-linux-triage, github-actions-hardening, grilling, multi-stage-dockerfile, prd, repo-standardizer, secret-scanning, security-review, structured-autonomy-generate, structured-autonomy-implement, structured-autonomy-plan, test-gap-audit, threat-model-analyst, verification-planning. skills-lock.json hat 27992 Bytes (Template 27799). docs/skills-review.md und scripts/skills-review-check.sh fehlen (Review-Register). Native Agenten: 8 (Template 7) mit zusaetzlichem fast-generic; Top-Level-Slim-Agents ebenfalls 8; Preset SubQSavantFree zusaetzlich. .opencode/plugins/bus-watcher vorhanden.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Fehlende Template-Skills geprueft und uebernommen oder projektspezifisch begruendet ausgelassen
- [x] #2 skills-lock.json aktualisiert; Hash-Werte stimmen
- [x] #3 docs/skills-review.md als Review-Register angelegt und mit scripts/skills-review-check.sh geprueft
- [x] #4 Abweichungen bei Agenten (fast-generic) und Presets in docs/agents.md dokumentiert oder angeglichen
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: validator
created: 2026-12-28T23:40:21Z

---

Test-Gate TASK-103: PASS.

Basis 757054a, HEAD 5eae558, Branch M13/task-103-abgleich-skills, Worktree worktrees/M13/task-103-abgleich-skills. Arbeitsbaum vor Pruefung sauber.

Rollen-Hoheit (Role:/Task: TASK-103 in allen Commits):
- 76cf812 Role: prover -> tests/unit/skills_review_check.bats (erlaubt: tests/ ohne Manifest)
- a9d608d Role: warden -> scripts/doctor.sh, scripts/skills-review-check.sh, skills-lock.json (erlaubt: scripts/, skills-lock.json)
- 5eae558 Role: governance -> 99 Dateien .agents/** + docs/{agents,index,quality,skills-review,suggested_skills}.md (erlaubt: .agents/, docs/)
Keine Pfade ausserhalb der Schreibhoheit; 108 Dateien gesamt (101 A, 7 M), keine unerwarteten Pfade.

Befehle und Exit-Codes (Logs: /tmp/opencode/validator-task103.neXj5p):
- bash -n scripts/skills-review-check.sh -> 0
- shellcheck scripts/*.sh .githooks/autohook.sh .githooks/hooks/*/* -> 0 (0 Befunde)
- yamllint . -> 0
- scripts/skills-review-check.sh --strict -> 0 ("[skills-review] OK alle 93 Lockfile-Skills sind im Register konsistent")
- scripts/doctor.sh -> 0 ("Projektbasis ist gesund")
- bats tests/unit/skills_review_check.bats -> 0 (9/9 ok)
- bats tests/unit -> 0 (259 ok, 0 not ok; kein stack_up-Flake, keine Wiederholung noetig)
- bash scripts/check-docs.sh --strict -> 0 (alle Top-Level-Dokumente im Index; 453 Links/Anker gueltig)
- bash scripts/check-markdownlint.sh -> 0 (0 Befunde, Baseline 0)
- python3 scripts/check-relative-links.py -> 0 (500 Links geprueft, 0 gebrochen)
- python3 -m json.tool skills-lock.json -> 0

Plausibilitaet skills-lock.json / docs/skills-review.md:
- Lock-Eintraege: 93 (vorher 69, +24); Register: 97 Skill-Zeilen, davon 74 bestanden, 23 ausstehend; 4 lokale Register-Eintraege ohne Lock (agent-bus, bash-linux, bash-scripting, verification-planning).
- Alle 93 Lock-Skills stehen im Register; 0 fehlende Eintraege. 89/89 Lock-Skills mit computedHash haben exakt den 12-Zeichen-Prefix im Register (0 Abweichungen); 4 Lock-Skills ohne computedHash (judge, omoslim-free-model-config, podman-fedora-rootless, project-manager-backlog) fuehren im Register "—".
- Lizenz: 10 Eintraege unbekannt -> MIT (ai-agent-security, container-hardening, container-scanning, docker-compose, linux-administration, linux-hardening, mcp-server-security, podman, podman-fedora-rootless, project-manager-backlog); 10 Alt-Eintraege ohne license-Feld fuehren im Register unveraendert "unbekannt".

Rust-Checks: entfallen, da git diff --name-status 757054a..5eae558 -- src crates proto services tests/Cargo.toml Cargo.toml Cargo.lock leer ist (keine Rust-/Manifest-Aenderungen). scripts/doctor.sh bestaetigt die Toolchain (cargo 1.100.1) und endet mit Exit 0.

Secrets/Pfade: Keine echten Secrets im Diff; 0 Treffer in Nicht-.agents-Dateien; die Muster in .agents/skills/security-review/references/{secret-patterns.md,vuln-categories.md} sind dokumentierte Beispiel-/Platzhalterwerte (u.a. AKIAIOSFODNN7EXAMPLE, hardcoded-password, hunter2, sk-..., BEGIN RSA PRIVATE KEY); keine IPv4-Adressen in hinzugefuegten Zeilen. Keine Aenderungen ausserhalb der erwarteten Pfade (.agents/, docs/, scripts/, skills-lock.json, tests/unit/skills_review_check.bats).

Hinweis: Die Task-Datei wird durch diesen Kommentar unstaged geaendert; sonst keine Arbeitsbaum-Aenderungen durch das Gate.

---

author: paladin
created: 2026-12-28T23:45:36Z

---

(eingetragen durch fast-generic, da paladin kein Shell/backlog hat) Review-Gate TASK-103: pass.

Keine blockierenden Befunde. scripts/skills-review-check.sh robust (set -euo pipefail, Quoting, kein eval, awk-Feldlogik, Exit-Codes, Pflicht-Header, keine stillen Fallbacks); doctor.sh-Einbindung advisory ohne Exitcode-Wirkung. skills-lock.json-Diff 757054a..5eae558: +24 Template-Eintraege exakt erwartet, 10 Lizenzwechsel unbekannt->MIT, keine Hash-Aenderungen an Bestandseintraegen. Uebernommene Skills: nur neuer ausfuehrbarer Inhalt test-gap-audit/scripts/coverage_map.py (stdlib+git, read-only, kein Shell), sonst Markdown/Referenzen; keine Schreibpfade ausserhalb des Projekt-Roots, keine Secret-Zugriffe; agent-bus/bash-linux/bash-scripting/verification-planning reine Doku. Register ehrlich (97 Eintraege: 74 bestanden aus Template-Review, 23 ausstehend), Hashes/ Lizenzen konsistent, docs/agents.md deskriptiv ohne Rechte-Erweiterung, quality/index/suggested_skills konsistent. Rollen-Scope je Commit passend (prover/warden/governance); Commit-Trailer ohne Shell nicht eigenstaendig per git log geprueft.

Nice-to-have (nicht blockierend): (1) .agents/skills/agent-bus/SKILL.md Z. 120 verweist auf AGENTS.md Abschnitt 4 (dort Sprache/Dokumentation; Council-Regeln stehen in Abschnitt 0 "Council-Voten") - Template-Originaltext, 1:1 uebernommen; (2) Register docs/skills-review.md Z. 50-52: Herkunft der bestanden-Urteile aus dem Template-Review expliziter benennen.

Nicht pruefbar ohne Shell: bats/shellcheck-Lauf, vollautomatischer Hash-Abgleich (manuelle Stichprobe ohne Abweichler).

---

author: chronicler
created: 2026-12-28T23:47:58Z

---

(eingetragen durch fast-generic, da chronicler kein Shell/backlog hat) Doku-Gate TASK-103: PASS.

CHANGELOG.md: TASK-103 unter [Unreleased] -> Added dokumentiert. README.md: Verweise auf Agenten-Doku und Skill-Review ergaenzt. docs/skills-review.md: Herkunft der bestandenen Template-Reviews und Hash-Nachweise erlaeutert; lokale Skills ohne Hash ausgenommen. docs/suggested_skills.md: Lockfile-Ausnahmen, Well-Known-Digests und versionierte .opencode/-Ausnahmen klargestellt. Doku-Konsistenz manuell geprueft (Register, Skript, Lockfile, Konfiguration, Skill-Bestand); kein automatischer Link-Check durch chronicler (Delta-Pruefung durch fast-generic: siehe Schritte 2). Offener Nice-to-have: Verweis in .agents/skills/agent-bus/SKILL.md Z. 120 (Template-Originaltext) nicht geaendert.

---

author: judge
created: 2026-12-28T23:51:52Z

---

Judge-Gate TASK-103: pass.

Basis 757054a, HEAD f0d9a49, Branch M13/task-103-abgleich-skills, Worktree worktrees/M13/task-103-abgleich-skills. Arbeitsbaum bis auf die unstaged geaenderte Task-Datei sauber (git status --porcelain: nur "M backlog/tasks/task-103 - Abgleich-_tpl_Project-Skills-Review-Register-und-Agenten-Konfiguration-angleichen.md").

AC-Pruefung (Belege aus dem Worktree):

#1 Fehlende Template-Skills geprueft und uebernommen: git diff --name-only --diff-filter=A 757054a..HEAD liefert genau 28 neue SKILL.md unter .agents/skills/ (agent-bus, architecture-blueprint-generator, audit-integrity, bash-linux, bash-scripting, breakdown-epic-pm, breakdown-feature-prd, breakdown-test, ci-cd-security, codeql, create-architectural-decision-record, create-implementation-plan, dependabot, editorconfig, fedora-linux-triage, github-actions-hardening, grilling, multi-stage-dockerfile, prd, repo-standardizer, secret-scanning, security-review, structured-autonomy-generate, structured-autonomy-implement, structured-autonomy-plan, test-gap-audit, threat-model-analyst, verification-planning), identisch mit der Liste in der Task-Beschreibung. .agents/skills zaehlt 97 Verzeichnisse. Alle 28 uebernommen, keine projektspezifische Auslassung noetig. Die 4 lokalen Skills ohne Lock-Eintrag (agent-bus, bash-linux, bash-scripting, verification-planning) sind im Register als "lokal" ausgewiesen. Erfuellt.

#2 skills-lock.json aktualisiert, Hash-Werte stimmen: 93 Eintraege (JSON-Schluessel "skills", version 2; vorher 69), 89 mit computedHash, 4 ohne (judge, omoslim-free-model-config, podman-fedora-rootless, project-manager-backlog). scripts/skills-review-check.sh --strict -> Exit 0 ("alle 93 Lockfile-Skills sind im Register konsistent"). Stichprobe 4 Hash-Praefixe im Register vorhanden (ai-agent-security cedf10fd7226, codeql 6423300c8b76, threat-model-analyst bb880dee7f90, test-gap-audit e8bd97ba89af). Erfuellt.

#3 Review-Register angelegt und geprueft: docs/skills-review.md vorhanden (170 Zeilen), Kopf "97 Eintraege, davon 74 bestanden und 23 ausstehend"; Tabelle zaehlt exakt 97 Skill-Zeilen (74 bestanden / 23 ausstehend). scripts/skills-review-check.sh --strict -> Exit 0. Skript traegt Pflicht-Header und set -euo pipefail (Zeile 1-5, 15); RED-Tests tests/unit/skills_review_check.bats 9/9 ok laut Test-Gate. Erfuellt.

#4 Abweichungen dokumentiert: docs/agents.md Abschnitt "Ausfuehrungsagent" (Z. 41-53) dokumentiert fast-generic (8 Agenten vs. 7 im Template, projektspezifisch) und Abschnitt "Presets" (Z. 62-72) die 7 Presets samt SubQSavantFree (projektspezifische Erweiterung, ueberschreibt 16 Agenten). Erfuellt.

Vorherige Gates gruen: validator (Test) PASS, paladin (Review) PASS, chronicler (Doku) PASS. Keine blockierenden offenen Auflagen; Nice-to-have .agents/skills/agent-bus/SKILL.md Z. 120 ist Template-Originaltext und nicht blockierend.

Kein Integrations-AC in der Task-Datei; daher keine Merge-/Commit-Auflagen im Judge-Gate. Integration folgt nach gruenen Gates gemaess DoD (Task-Datei committen Role: backlog, Push/PR/CI, Merge via PR, Sync 0 0, Cleanup, Done).

Keine Secrets.

---

author: orchestrator
created: 2026-12-29T00:05:28Z

---

Integrationsbeleg (Orchestrator): PR #60 gemergt (https://github.com/mc-chaos/verteilter-taschenrechner-rust/pull/60), Merge-Commit 705c627 (2026-12-29T00:04:50Z); CI 18/19 pass (1 Robot-Auth-Fail bekannter Redis-Stream-502-Flake, nicht required; Secret-Scan required per Rerun pass); 0 offene Review-Threads; main sync 0 0; Worktree/Branch M13/task-103-abgleich-skills aufgeraeumt; AC #1-#4 im Feature-Branch abgehakt und gemergt; Gates: Test PASS, Review PASS, Doku-Gate PASS, Judge PASS. Offener Nice-to-have (Template-Originaltext .agents/skills/agent-bus/SKILL.md Z. 120 Abschnittsverweis) im Review vermerkt.

---
<!-- COMMENTS:END -->
