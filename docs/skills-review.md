# Skill-Review

[README.md](../README.md) → [docs/index.md](index.md) → **skills-review.md**

Review-Nachweis für die Agent-Skills unter `.agents/skills/`.
Rückverweis: [AGENTS.md](../AGENTS.md) und
[Sicherheit](security.md).

## 1. Zweck

Für jeden installierten Skill gibt es einen Eintrag. Das Register zeigt, welche
Skills vorhanden sind, woher sie stammen und ob sie geprüft wurden. Ein Skill
ohne Eintrag wird nicht verwendet.

Quelle für Herkunft, Lizenz und Hash der gepinnten Skills ist
[skills-lock.json](../skills-lock.json). Die Tabelle zeigt die ersten zwölf
Zeichen von `computedHash`; der vollständige Hash steht in der Lock-Datei.
Skills ohne Lock-Eintrag oder ohne berechneten Hash tragen `—`.

## 2. Regel

- Ändert sich der Hash eines Skills, ist ein neuer Review nötig.
- Ein Skill ohne Eintrag wird nicht verwendet.
- Der Status ist ehrlich: Ohne durchgeführte Prüfung bleibt er
  `ausstehend`, auch wenn der Skill bereits verwendet wird.

## 3. Statuswerte

| Status | Bedeutung |
| --- | --- |
| `ausstehend` | Nutzung erlaubt, Prüfung noch offen |
| `bestanden` | Geprüft und freigegeben |
| `abgelehnt` | Nicht nutzen |

## 4. Review-Checkliste

- **Herkunft:** Quelle und Commit sind in `skills-lock.json` nachvollziehbar.
- **Lizenz:** deklariert und mit der Nutzung im Projekt vereinbar.
- **Ausführbare Dateien:** Skripte, Hooks und Binärdateien im Skill prüfen.
- **Netzwerk- und Secret-Zugriffe:** keine unerwarteten Aufrufe, kein Lesen
  oder Senden von Zugangsdaten.
- **Schreibpfade:** keine Schreibzugriffe außerhalb des Projekt-Roots.

Die Prüfung beschreibt Befunde mit Pfad und konkretem Inhalt. Ein Review darf
nicht behaupten, dass alle installierten Skills geprüft wurden, solange ein
Eintrag `ausstehend` ist.

## 5. Übersicht

Stand 2026-12-29: 97 Einträge, davon 74 `bestanden` und 23 `ausstehend`.
`Geprüft am` nennt das Datum der dokumentierten Prüfung. Projekt-eigene Skills
stehen zunächst auf `ausstehend`, wenn kein Review-Nachweis im Projekt vorliegt.
Die 74 `bestanden`-Einträge umfassen Skills aus dem Template-Review. Bei
gepinnten Upstream-Ständen belegt der gekürzte Hash die Zuordnung zum
vollständigen Wert in `skills-lock.json`; lokale Skills ohne Hash sind in der
Tabelle entsprechend ausgewiesen.

| Skill | Quelle | Lizenz | Hash (skills-lock.json) | Status | Geprüft am | Anmerkungen |
| --- | --- | --- | --- | --- | --- | --- |
| `agent-bus` | lokal | GPL-3.0 | — | bestanden | 2026-12-22 | nicht in `skills-lock.json`; Lizenz vom Menschen bestätigt |
| `ai-agent-security` | BagelHole/DevOps-Security-Agent-Skills | MIT | `cedf10fd7226` | bestanden | 2026-12-22 | — |
| `api-design-principles` | wshobson/agents | MIT | `cd8889e86d65` | bestanden | 2026-12-22 | Beispiel-Template bindet alle Interfaces und erlaubt CORS *, nur Beispielcode |
| `architecture-blueprint-generator` | github/awesome-copilot | MIT | `c18a34455f29` | bestanden | 2026-12-24 | — |
| `audit-integrity` | github/awesome-copilot | MIT | `c6592ec70f25` | bestanden | 2026-12-24 | nur Markdown; verweist auf Sicherheitsdokumentation |
| `bash-defensive-patterns` | wshobson/agents | MIT | `ef4e019e1278` | bestanden | 2026-12-22 | — |
| `bash-linux` | lokal (Kopie eines globalen User-Skills) | MIT | — | bestanden | 2026-12-24 | lokale Kopie eines globalen User-Skills; Lizenz MIT vom Menschen bestätigt; Dokumentation enthält Beispiele zu Netzwerkabruf und Prozess-Abbruch |
| `bash-scripting` | lokal (Kopie eines globalen User-Skills) | MIT | — | bestanden | 2026-12-24 | lokale Kopie eines globalen User-Skills; Lizenz MIT vom Menschen bestätigt |
| `bats-testing-patterns` | wshobson/agents | MIT | `352fe7871adc` | bestanden | 2026-12-22 | — |
| `brainstorming` | obra/superpowers | MIT | `a7424777b7f8` | bestanden | 2026-12-22 | lokal modifiziert (Telemetrie aus); lokaler Server und Schreibzugriffe auf benutzergesteuerte Verzeichnisse; Branding-Abruf lokal aus |
| `breakdown-epic-pm` | github/awesome-copilot | MIT | `4dbcfce6d8ff` | bestanden | 2026-12-24 | Ausgaben unter `docs/ways-of-work/` |
| `breakdown-feature-prd` | github/awesome-copilot | MIT | `b4193e634ea5` | bestanden | 2026-12-24 | Ausgaben unter `docs/ways-of-work/` |
| `breakdown-test` | github/awesome-copilot | MIT | `782a89222dbe` | bestanden | 2026-12-24 | Vorlagen unter `docs/ways-of-work/` |
| `caveman` | JuliusBrussee/caveman | Apache-2.0 | `b51af74aacda` | bestanden | 2026-12-22 | lokal modifiziert |
| `caveman-commit` | JuliusBrussee/caveman | Apache-2.0 | `2c1472fb59ee` | bestanden | 2026-12-22 | lokal modifiziert |
| `ci-cd-security` | superagent-ai/skills | MIT | `e867152a9265` | bestanden | 2026-12-22 | Lizenz vom Menschen bestätigt |
| `code-review-excellence` | wshobson/agents | MIT | `1cc17f0cc82c` | bestanden | 2026-12-22 | — |
| `codeql` | github/awesome-copilot | MIT | `6423300c8b76` | bestanden | 2026-12-24 | Dokumentation nennt eine GitHub-Token-Umgebungsvariable und GitHub-Download; keine Secrets |
| `container-hardening` | BagelHole/DevOps-Security-Agent-Skills | MIT | `66d7207f8ed9` | bestanden | 2026-12-22 | — |
| `container-scanning` | BagelHole/DevOps-Security-Agent-Skills | MIT | `8be500a1655f` | bestanden | 2026-12-22 | — |
| `create-architectural-decision-record` | github/awesome-copilot | MIT | `39fdd31681a0` | bestanden | 2026-12-24 | legt ADR unter `docs/adr/` an |
| `create-implementation-plan` | github/awesome-copilot | MIT | `c84cea419c51` | bestanden | 2026-12-24 | nur lokale grep-/sed-Snippets |
| `dependabot` | github/awesome-copilot | MIT | `e7dcdefae426` | bestanden | 2026-12-24 | Beispiele mit Secret-Platzhaltern und Registry-URLs, keine Skripte |
| `docker-compose` | BagelHole/DevOps-Security-Agent-Skills | MIT | `825190e3b81a` | bestanden | 2026-12-22 | Demo-Passwort ist Platzhalter, kein echtes Secret |
| `documentation-writer` | github/awesome-copilot | MIT | `b2de0a266264` | bestanden | 2026-12-22 | lokal modifiziert |
| `e2e-testing-patterns` | wshobson/agents | MIT | `4cbd1f546414` | bestanden | 2026-12-22 | — |
| `editorconfig` | github/awesome-copilot | MIT | `e2950e14f775` | bestanden | 2026-12-24 | — |
| `fedora-linux-triage` | github/awesome-copilot | MIT | `96f363d593ab` | bestanden | 2026-12-22 | Lizenz vom Menschen bestätigt |
| `frontend-craft` | sentimony/skills | MIT | `08b00d4b0b31` | bestanden | 2026-12-22 | — |
| `frontend-design` | anthropics/skills | Apache-2.0 | `83485963700b` | bestanden | 2026-12-22 | — |
| `gh-cli` | logicrw/gh-cli-skill | MIT | `cc2f7d1ec645` | bestanden | 2026-12-22 | lokal modifiziert |
| `git-guardrails-claude-code` | mattpocock/skills | MIT | `7aa92e9d469c` | bestanden | 2026-12-22 | kann Hooks in ein benutzerlokales Verzeichnis schreiben (nutzerinitiiert) |
| `github-actions-hardening` | github/awesome-copilot | MIT | `ce7df8e90622` | bestanden | 2026-12-24 | Dokumentation mit absichtlich unsicheren Beispielen, keine Ausführung |
| `grilling` | mattpocock/skills | MIT | `d5a97de4772c` | bestanden | 2026-12-22 | Lizenz vom Menschen bestätigt |
| `javascript-testing-patterns` | wshobson/agents | MIT | `df9a91c014dd` | bestanden | 2026-12-22 | — |
| `judge` | lokal | projekteigen | — | bestanden | 2026-12-22 | Projekt-Skill, kein Upstream |
| `k8s-security-policies` | wshobson/agents | MIT | `e53f7f282fa2` | bestanden | 2026-12-22 | — |
| `linux-administration` | BagelHole/DevOps-Security-Agent-Skills | MIT | `d51da00919a7` | bestanden | 2026-12-22 | — |
| `linux-hardening` | BagelHole/DevOps-Security-Agent-Skills | MIT | `1d8e460d2145` | bestanden | 2026-12-22 | `harden-system.sh --apply` schreibt in Systemverzeichnisse (Symlink-Race; `mktemp` empfohlen); `audit-system.sh` liest eine Passwortdatei |
| `m01-ownership` | actionbook/rust-skills@5c40d3ad785193231b7d0dbfb8e1eb447e5edd94 | unbekannt | `22986aee2b6f` | ausstehend | — | kein Review-Nachweis im Projekt |
| `m06-error-handling` | actionbook/rust-skills@5c40d3ad785193231b7d0dbfb8e1eb447e5edd94 | unbekannt | `f0a50a2dc227` | ausstehend | — | kein Review-Nachweis im Projekt |
| `m07-concurrency` | actionbook/rust-skills@5c40d3ad785193231b7d0dbfb8e1eb447e5edd94 | unbekannt | `f4a702546491` | ausstehend | — | kein Review-Nachweis im Projekt |
| `m10-performance` | actionbook/rust-skills@5c40d3ad785193231b7d0dbfb8e1eb447e5edd94 | unbekannt | `d936b9cbe295` | ausstehend | — | kein Review-Nachweis im Projekt |
| `mcp-server-security` | BagelHole/DevOps-Security-Agent-Skills | MIT | `f69ce1fab34d` | bestanden | 2026-12-22 | — |
| `modern-javascript-patterns` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `9b0a9226c700` | ausstehend | — | kein Review-Nachweis im Projekt |
| `multi-stage-dockerfile` | github/awesome-copilot | MIT | `c74ad7dbfdc5` | bestanden | 2026-12-22 | Lizenz vom Menschen bestätigt |
| `omoslim-free-model-config` | yekai1024/omoslim-free-model-config | MIT | — | bestanden | 2026-12-22 | Hash nicht berechnet, lokal angepasst; eingecheckte Bytecode-Datei entfernen |
| `opentelemetry` | grafana/skills | Apache-2.0 | `e4302d3369cb` | bestanden | 2026-12-22 | — |
| `playwright-best-practices` | currents-dev/playwright-best-practices-skill | MIT | `111e9d3e9d63` | bestanden | 2026-12-22 | — |
| `podman` | BagelHole/DevOps-Security-Agent-Skills | MIT | `7495b1893fde` | bestanden | 2026-12-22 | — |
| `podman-fedora-rootless` | lokal | MIT | — | bestanden | 2026-12-22 | Projekt-Skill, kein Upstream; Lizenz vom Menschen bestätigt |
| `ponytail` | DietrichGebert/ponytail | MIT | `56d72677aca0` | bestanden | 2026-12-22 | lokal modifiziert |
| `postgresql-code-review` | github/awesome-copilot | MIT | `a847ed08b9b1` | bestanden | 2026-12-22 | — |
| `prd` | github/awesome-copilot | MIT | `424b3e518d54` | bestanden | 2026-12-24 | Frontmatter MIT |
| `project-manager-backlog` | lokal | MIT | — | bestanden | 2026-12-22 | Projekt-Skill, kein Upstream; Lizenz vom Menschen bestätigt |
| `pytest-coverage` | github/awesome-copilot@72b50b3a8e3730d0d4f715cb8202740894414f74 | MIT | `5ebf8e7f62e9` | ausstehend | — | kein Review-Nachweis im Projekt |
| `python-code-style` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `ac7538b1ccb0` | ausstehend | — | kein Review-Nachweis im Projekt |
| `python-configuration` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `ecc7b745bf51` | ausstehend | — | kein Review-Nachweis im Projekt |
| `python-design-patterns` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `bb31c26764cb` | ausstehend | — | kein Review-Nachweis im Projekt |
| `python-performance-optimization` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `81a1369058d4` | ausstehend | — | kein Review-Nachweis im Projekt |
| `python-testing-patterns` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `8113c05a831d` | ausstehend | — | kein Review-Nachweis im Projekt |
| `repo-standardizer` | github/awesome-copilot | MIT | `617dc57f3522` | bestanden | 2026-12-24 | Dokumentation weist gh-Aufrufe und Git-Schreibbefehle an; Templates harmlos |
| `rf-appium` | manykarim/robotframework-agentskills@b1d5f82f8ade01419f3e76d33c4abadf867cbfc0 | Apache-2.0 | `c605084a8645` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rf-browser` | manykarim/robotframework-agentskills | Apache-2.0 | `753d41ee82f6` | bestanden | 2026-12-22 | — |
| `rf-language` | manykarim/robotframework-agentskills | Apache-2.0 | `9f82f4c4a6c0` | bestanden | 2026-12-22 | — |
| `rf-platynui` | manykarim/robotframework-agentskills@b1d5f82f8ade01419f3e76d33c4abadf867cbfc0 | Apache-2.0 | `d8cd120e41aa` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rf-python-library` | manykarim/robotframework-agentskills | Apache-2.0 | `726ea07a2889` | bestanden | 2026-12-22 | — |
| `rf-requests` | manykarim/robotframework-agentskills | Apache-2.0 | `2e1a71700b72` | bestanden | 2026-12-22 | — |
| `rf-restinstance` | manykarim/robotframework-agentskills | Apache-2.0 | `5d9d5e1b2659` | bestanden | 2026-12-22 | — |
| `rf-selenium` | manykarim/robotframework-agentskills@b1d5f82f8ade01419f3e76d33c4abadf867cbfc0 | Apache-2.0 | `254967e3cbfd` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rf-setup` | manykarim/robotframework-agentskills | Apache-2.0 | `a9afd3604efc` | bestanden | 2026-12-22 | — |
| `rust-async-patterns` | wshobson/agents@ec7a90c03fcb6a453bf79e14de611b23d04c1c53 | unbekannt | `286b73077a43` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rust-best-practices` | apollographql/skills@02e1fc572a830921a7109d34b566289d05117389 | MIT | `7e12e68aa501` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rust-refactor-helper` | actionbook/rust-skills@5c40d3ad785193231b7d0dbfb8e1eb447e5edd94 | unbekannt | `d8617e08e5be` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rust-review` | trailofbits/skills@c8b882174a4a67ef0ff56ea9eb1f02fd62e764e5 | unbekannt | `76c1eca6f754` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rust-sanitizers-miri` | mohitmishra786/low-level-dev-skills@92ded2dd7e5bd291ad798571dfca5b226b229a2c | unbekannt | `5c63af858291` | ausstehend | — | kein Review-Nachweis im Projekt |
| `rust-testing` | affaan-m/ECC@055ab4aecca6096ca4c569195bd5392ad80f69e7 | unbekannt | `4a16853504a8` | ausstehend | — | kein Review-Nachweis im Projekt |
| `secret-hygiene` | sentimony/skills | MIT | `f0999f70028d` | bestanden | 2026-12-22 | — |
| `secret-scanning` | github/awesome-copilot | MIT | `8dde2bc195cf` | bestanden | 2026-12-24 | Dokumentation nennt Force-Push und History-Bereinigung (Remediation) |
| `secrets-management` | wshobson/agents | MIT | `29151cb60e64` | bestanden | 2026-12-22 | — |
| `security-review` | github/awesome-copilot | MIT | `17a664332a57` | bestanden | 2026-12-24 | nur Referenz-Markdown, keine Skripte |
| `shellcheck-configuration` | wshobson/agents | MIT | `e4a65482cd93` | bestanden | 2026-12-22 | — |
| `sql-code-review` | github/awesome-copilot | MIT | `843182cd2360` | bestanden | 2026-12-22 | — |
| `structured-autonomy-generate` | github/awesome-copilot | MIT | `b087f589e439` | bestanden | 2026-12-24 | Ausgaben unter `plans/` |
| `structured-autonomy-implement` | github/awesome-copilot | MIT | `daafe6123fc1` | bestanden | 2026-12-24 | — |
| `structured-autonomy-plan` | github/awesome-copilot | MIT | `914dcf21c0bd` | bestanden | 2026-12-24 | plant und speichert unter `plans/` |
| `supabase-postgres-best-practices` | supabase-rls-kit.surge.sh (well-known) | unbekannt | `d6d09ca8383a` | ausstehend | — | kein Review-Nachweis im Projekt |
| `systematic-debugging` | obra/superpowers | MIT | `79ff05831753` | bestanden | 2026-12-22 | lokal modifiziert |
| `tdd` | mattpocock/skills | MIT | `e3e0f78ff1c2` | bestanden | 2026-12-22 | — |
| `test-gap-audit` | github/awesome-copilot | MIT | `e8bd97ba89af` | bestanden | 2026-12-24 | Skript `coverage_map.py` (stdlib+git, nur lesend); Frontmatter MIT |
| `threat-model-analyst` | github/awesome-copilot | MIT | `bb880dee7f90` | bestanden | 2026-12-24 | nur Markdown-Referenzen mit Doku-URLs |
| `typescript-advanced-types` | wshobson/agents@31c8c6b062bfdd68486c5af0792d050ea0157213 | MIT | `34c5b3863fde` | ausstehend | — | kein Review-Nachweis im Projekt |
| `verification-planning` | lokal (Kopie aus oh-my-opencode-slim) | MIT | — | bestanden | 2026-12-24 | lokale Kopie aus oh-my-opencode-slim (Paket MIT), kein Lock-Eintrag |
| `vitest` | antfu/skills@891e3274dce6202665d6ad8bf5c5e629c102f31f | MIT | `bd95e41d66d7` | ausstehend | — | kein Review-Nachweis im Projekt |
| `web-design-reviewer` | github/awesome-copilot | MIT | `73ae10d78050` | bestanden | 2026-12-22 | — |
| `webapp-testing` | anthropics/skills | Apache-2.0 | `48cd9a742a59` | bestanden | 2026-12-22 | Beispielskripte schreiben außerhalb des Projekt-Roots; `with_server.py` führt übergebene Kommandos aus |
| `writing-plans` | obra/superpowers | MIT | `ef082ddb5354` | bestanden | 2026-12-22 | lokal modifiziert |

## 6. Pflege

- Ein neuer Skill wird zuerst in `skills-lock.json` geführt und dann hier mit
  Status `ausstehend` eingetragen.
- Nach einem Review wird Status, Datum und Ergebnis in der `Anmerkungen`-Spalte
  nachgetragen; Details gehören in einen verlinkten Nachweis.
- Ändert sich ein Hash, wird der Status auf `ausstehend` zurückgesetzt.
- `scripts/skills-review-check.sh` gleicht die Übersicht mit
  `skills-lock.json` ab: Es meldet fehlende Einträge, abweichende Hashes und
  Skills mit Status `abgelehnt`. Bei einer Hash-Abweichung ist ein neuer
  Review nötig (Abschnitt 2).

Zurück zum [Index](index.md).
