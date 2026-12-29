# Suggested Skills

[README.md](../README.md) → [docs/index.md](index.md) →
**suggested_skills.md**

Installierte Agent-Skills in diesem Projekt und ihre Herkunft. Externe Skills
und erfasste lokale Skills stehen in `skills-lock.json`; vier installierte
Skills haben derzeit keinen Lock-Eintrag.

> Skills werden gemäß `AGENTS.md` (Abschnitt 3, „Ablage von Agents und Agent
> Skills") unter `.agents/skills/<skill-name>/` abgelegt. Nicht portable
> lokale LLM-Konfiguration wird nicht versioniert; die in `AGENTS.md`
> genannten portablen Ausnahmen unter `.opencode/` sind versioniert.

## Herkunft

Externe Skills stammen aus den unten genannten Quellen und sind in
`skills-lock.json` mit Quelle und Commit beziehungsweise Well-Known-Digest
gepinnt. `project-manager-backlog`, `judge` und `podman-fedora-rootless` sind
lokal gepflegt; dafür ist keine externe Quelle dokumentiert.

## Installation (externe Quellen)

```bash
# Caveman (Token-Effizienz)
npx skills add JuliusBrussee/caveman

# Ponytail (schlanker, YAGNI-orientierter Code)
npx skills add DietrichGebert/ponytail

# Documentation Writer (Diátaxis)
npx skills add github/awesome-copilot

# GitHub CLI
npx skills add logicrw/gh-cli-skill

# Superpowers (brainstorming, systematic-debugging, writing-plans)
npx skills add obra/superpowers

# OpenTelemetry
npx skills add grafana/skills

# Playwright
npx skills add currents-dev/playwright-best-practices-skill

# Vitest
npx skills add antfu/skills

# pytest-Coverage
npx skills add github/awesome-copilot

# oh-my-opencode-slim Free-Preset
# Die mitgelieferte Kopie ist lokal angepasst; ein Klon überschreibt diese
# Anpassung.
git clone --depth 1 https://github.com/yekai1024/omoslim-free-model-config.git .agents/skills/omoslim-free-model-config
rm -rf .agents/skills/omoslim-free-model-config/.git
```

## Installierte Skills

Vollständige Liste des installierten Bestands (Stand: 97 Skills; 93 Einträge
in `skills-lock.json` und vier Skills ohne Lock-Eintrag).
Den Zweck eines Skills beschreibt seine `SKILL.md` unter
`.agents/skills/<name>/`.

| Skill | Quelle | Lizenz | Scope |
|---|---|---|---|
| `agent-bus` | lokal (Kopie aus dem Projekt-Template) | GPL-3.0 | local |
| `ai-agent-security` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `api-design-principles` | wshobson/agents | MIT | upstream |
| `architecture-blueprint-generator` | github/awesome-copilot | MIT | upstream |
| `audit-integrity` | github/awesome-copilot | MIT | upstream |
| `bash-defensive-patterns` | wshobson/agents | MIT | upstream |
| `bash-linux` | lokal (Kopie eines globalen User-Skills) | MIT | local |
| `bash-scripting` | lokal (Kopie eines globalen User-Skills) | MIT | local |
| `bats-testing-patterns` | wshobson/agents | MIT | upstream |
| `brainstorming` | obra/superpowers | MIT | upstream |
| `breakdown-epic-pm` | github/awesome-copilot | MIT | upstream |
| `breakdown-feature-prd` | github/awesome-copilot | MIT | upstream |
| `breakdown-test` | github/awesome-copilot | MIT | upstream |
| `caveman` | JuliusBrussee/caveman | Apache-2.0 | upstream |
| `caveman-commit` | JuliusBrussee/caveman | Apache-2.0 | upstream |
| `ci-cd-security` | superagent-ai/skills | MIT | upstream |
| `code-review-excellence` | wshobson/agents | MIT | upstream |
| `codeql` | github/awesome-copilot | MIT | upstream |
| `container-hardening` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `container-scanning` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `create-architectural-decision-record` | github/awesome-copilot | MIT | upstream |
| `create-implementation-plan` | github/awesome-copilot | MIT | upstream |
| `dependabot` | github/awesome-copilot | MIT | upstream |
| `docker-compose` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `documentation-writer` | github/awesome-copilot | MIT | upstream |
| `e2e-testing-patterns` | wshobson/agents | MIT | upstream |
| `editorconfig` | github/awesome-copilot | MIT | upstream |
| `fedora-linux-triage` | github/awesome-copilot | MIT | upstream |
| `frontend-craft` | sentimony/skills | MIT | upstream |
| `frontend-design` | anthropics/skills | Apache-2.0 | upstream |
| `gh-cli` | logicrw/gh-cli-skill | MIT | upstream |
| `git-guardrails-claude-code` | mattpocock/skills | MIT | upstream |
| `github-actions-hardening` | github/awesome-copilot | MIT | upstream |
| `grilling` | mattpocock/skills | MIT | upstream |
| `javascript-testing-patterns` | wshobson/agents | MIT | upstream |
| `judge` | lokal, keine externe Quelle dokumentiert | projekteigen | project |
| `k8s-security-policies` | wshobson/agents | MIT | upstream |
| `linux-administration` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `linux-hardening` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `m01-ownership` | actionbook/rust-skills | unbekannt | upstream |
| `m06-error-handling` | actionbook/rust-skills | unbekannt | upstream |
| `m07-concurrency` | actionbook/rust-skills | unbekannt | upstream |
| `m10-performance` | actionbook/rust-skills | unbekannt | upstream |
| `mcp-server-security` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `modern-javascript-patterns` | wshobson/agents | MIT | upstream |
| `multi-stage-dockerfile` | github/awesome-copilot | MIT | upstream |
| `omoslim-free-model-config` | yekai1024/omoslim-free-model-config | MIT | upstream |
| `opentelemetry` | grafana/skills | Apache-2.0 | upstream |
| `playwright-best-practices` | currents-dev/playwright-best-practices-skill | MIT | upstream |
| `podman` | BagelHole/DevOps-Security-Agent-Skills | MIT | upstream |
| `podman-fedora-rootless` | lokal, keine externe Quelle dokumentiert | MIT | project |
| `ponytail` | DietrichGebert/ponytail | MIT | upstream |
| `postgresql-code-review` | github/awesome-copilot | MIT | upstream |
| `prd` | github/awesome-copilot | MIT | upstream |
| `project-manager-backlog` | lokal, keine externe Quelle dokumentiert | MIT | project |
| `repo-standardizer` | github/awesome-copilot | MIT | upstream |
| `pytest-coverage` | github/awesome-copilot | MIT | upstream |
| `python-code-style` | wshobson/agents | MIT | upstream |
| `python-configuration` | wshobson/agents | MIT | upstream |
| `python-design-patterns` | wshobson/agents | MIT | upstream |
| `python-performance-optimization` | wshobson/agents | MIT | upstream |
| `python-testing-patterns` | wshobson/agents | MIT | upstream |
| `rf-appium` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-browser` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-language` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-platynui` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-python-library` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-requests` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-restinstance` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-selenium` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rf-setup` | manykarim/robotframework-agentskills | Apache-2.0 | upstream |
| `rust-async-patterns` | wshobson/agents | unbekannt | upstream |
| `rust-best-practices` | apollographql/skills | MIT | upstream |
| `rust-refactor-helper` | actionbook/rust-skills | unbekannt | upstream |
| `rust-review` | trailofbits/skills | unbekannt | upstream |
| `rust-sanitizers-miri` | mohitmishra786/low-level-dev-skills | unbekannt | upstream |
| `rust-testing` | affaan-m/ECC | unbekannt | upstream |
| `secret-hygiene` | sentimony/skills | MIT | upstream |
| `secret-scanning` | github/awesome-copilot | MIT | upstream |
| `secrets-management` | wshobson/agents | MIT | upstream |
| `security-review` | github/awesome-copilot | MIT | upstream |
| `shellcheck-configuration` | wshobson/agents | MIT | upstream |
| `sql-code-review` | github/awesome-copilot | MIT | upstream |
| `structured-autonomy-generate` | github/awesome-copilot | MIT | upstream |
| `structured-autonomy-implement` | github/awesome-copilot | MIT | upstream |
| `structured-autonomy-plan` | github/awesome-copilot | MIT | upstream |
| `supabase-postgres-best-practices` | supabase-rls-kit.surge.sh | unbekannt | upstream |
| `systematic-debugging` | obra/superpowers | MIT | upstream |
| `tdd` | mattpocock/skills | MIT | upstream |
| `test-gap-audit` | github/awesome-copilot | MIT | upstream |
| `threat-model-analyst` | github/awesome-copilot | MIT | upstream |
| `typescript-advanced-types` | wshobson/agents | MIT | upstream |
| `verification-planning` | lokal (Kopie aus oh-my-opencode-slim) | MIT | local |
| `vitest` | antfu/skills | MIT | upstream |
| `web-design-reviewer` | github/awesome-copilot | MIT | upstream |
| `webapp-testing` | anthropics/skills | Apache-2.0 | upstream |
| `writing-plans` | obra/superpowers | MIT | upstream |

## Hinweise

- Nach der Installation prüfen, dass die Skills unter `.agents/skills/` liegen.
- Der gepinnte Bestand ist in `skills-lock.json` dokumentiert; vier installierte
  Skills haben derzeit keinen Lock-Eintrag.
- `.agents/` ist von den Projekt-Lintern ausgeschlossen (vendorte Fremd-Skills).
- Neue Skills vor Verwendung einem Security-Review unterziehen
  (siehe `AGENTS.md`, Abschnitt 2 und 3).
- `omoslim-free-model-config` pflegt die Modell-Konfiguration des jeweiligen
  Rechners. Er ist nur für Projekte sinnvoll, die oh-my-opencode-slim mit
  einem Free-Preset betreiben; ein Projekt ohne dieses Setup kann ihn
  entfernen. Die lokale Anpassung steht in `SKILL.md` unter „Lokale Anpassung
  in diesem Projekt".

## Governance

- Quelle prüfen: Security-Audit, Reputation, keine Netzwerk- oder
  Credential-Zugriffe im Skill.
- `skills-lock.json` führt die gepinnten externen Skills mit Quelle und Commit
  beziehungsweise Well-Known-Digest sowie die dort erfassten lokalen Skills.
  Vier installierte Skills haben derzeit keinen Lock-Eintrag; sie stehen im
  Review-Register.
- Kein Ersatz durch einen ähnlich klingenden Skill. Fehlt der passende Skill,
  wird er angefordert und der Task geht auf `Blocked`.
- Ungenutzte Skills entfernen — dieselbe Logik wie bei toter Dokumentation.
- Skills dürfen keine Gates, Hooks oder Schreibhoheit aushebeln.
- Installation ist eine neue Abhängigkeit: dokumentieren und prüfen.

## Skills installieren

Skills werden **immer projektlokal** installiert, nie global. Ein global
installierter Skill ist nicht Teil des Projekts, nicht gepinnt und auf keinem
anderen Rechner vorhanden.

```bash
cd <projekt-wurzel>
npx skills add <owner>/<repo>@<skill> -p -y
```

- `-p` erzwingt die projektlokale Installation. `-g` ist nicht zulaessig.
- `-y` ueberspringt die Rueckfrage. `--bypass-audit` ist **nicht** zulaessig;
  die Sicherheitspruefung der CLI ist Teil des Reviews.
- Der Skill landet in `.agents/skills/<name>/` und erhaelt einen Eintrag in
  `skills-lock.json`.

### Nach jeder Installation pruefen

`npx skills add` synchronisiert das Lockfile mit dem Bild der CLI und kann
dabei Skills entfernen, die es nicht kennt. Ein beobachteter Fall: Zwei
vorhandene Skills wurden im Haupt-Checkout geloescht, waehrend die
Installation in einem Worktree lief.

Deshalb gilt nach **jeder** Installation:

```bash
cd <haupt-checkout>
git status --short
```

Ist der Haupt-Checkout nicht leer, ist die Installation nicht fertig. Der
Zustand wird geprueft und entweder wiederhergestellt oder als eigene Aenderung
committet — nie stillschweigend uebernommen.

### Lockfile vervollstaendigen

Der CLI-Default traegt nicht alle Felder, die die Vorlage fuehrt. Nach der
Installation sind zu ergaenzen:

- `license` — aus der LICENSE-Datei im gepinnten Commit
- `skillPathScope` — `upstream` fuer externe, `project` fuer eigene Skills
- die LICENSE-Datei im Skill-Verzeichnis, wie bei den vorhandenen Skills

Fehlt eine Lizenz und laesst sie sich nicht ermitteln, steht `unbekannt` im
Lockfile. Erfunden wird nichts.
