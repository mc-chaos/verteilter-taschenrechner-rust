# Suggested Skills

Installierte Agent-Skills in diesem Projekt und ihre Herkunft. Der installierte
Stand ist in `skills-lock.json` gepinnt.

> Skills werden gemäß `AGENTS.md` (Abschnitt 3, „Ablage von Agents und Agent
> Skills") unter `.agents/skills/<skill-name>/` abgelegt. Nicht portable
> LLM-Verzeichnisse (`.claude/`, `.opencode/`) werden nicht versioniert.

## Herkunft

Externe Skills stammen aus den unten genannten Quellen und sind in
`skills-lock.json` mit Quelle und Commit gepinnt. `project-manager-backlog`,
`judge` und `podman-fedora-rootless` sind lokal gepflegt; dafür ist keine
externe Quelle dokumentiert.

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

| Skill | Herkunft | Zweck | Lizenz |
|-------|----------|-------|--------|
| `brainstorming` | extern: `obra/superpowers` | Pflicht vor kreativer Arbeit: Ideen, Anforderungen und Pläne ausarbeiten | MIT |
| `caveman` | extern: `JuliusBrussee/caveman` | Knapper Antwortstil, alle technischen Fakten bleiben erhalten | Apache-2.0 |
| `caveman-commit` | extern: `JuliusBrussee/caveman` | Conventional-Commit-Nachricht, auf die Absicht komprimiert | Apache-2.0 |
| `documentation-writer` | extern: `github/awesome-copilot` | Technische Dokumentation nach dem Diátaxis-Framework | MIT |
| `gh-cli` | extern: `logicrw/gh-cli-skill` | GitHub-Operationen über die `gh`-CLI | MIT |
| `judge` | lokal, keine externe Quelle dokumentiert | Judge-Gate: Abnahmekriterien und Nachweisvollständigkeit prüfen | projekteigen |
| `omoslim-free-model-config` | extern: `yekai1024/omoslim-free-model-config` | Free-Preset von oh-my-opencode-slim mit dem Live-Modellkatalog abgleichen | MIT |
| `opentelemetry` | extern: `grafana/skills` | Instrumentierung, OTLP-Export, Collector und Backend-Anbindung | Apache-2.0 |
| `playwright-best-practices` | extern: `currents-dev/playwright-best-practices-skill` | Playwright-Tests: Selektoren, Warten, Flakiness, POM, CI | MIT |
| `podman-fedora-rootless` | lokal, keine externe Quelle dokumentiert | Rootless Podman auf Fedora: Containerfiles, Compose, SELinux, Netzwerk | unbekannt |
| `ponytail` | extern: `DietrichGebert/ponytail` | Schlanker Modus: kleinste vollständige Lösung | MIT |
| `ponytail-audit` | extern: `DietrichGebert/ponytail` | Repo-Audit (Bugs, Sicherheit, Last, fehlende Tests, Bloat) | MIT |
| `ponytail-debt` | extern: `DietrichGebert/ponytail` | Debt-Ledger aller `shortcut:`-Kommentare | MIT |
| `project-manager-backlog` | lokal, keine externe Quelle dokumentiert | Aufgaben mit der `backlog`-CLI anlegen, pflegen und prüfen | unbekannt |
| `pytest-coverage` | extern: `github/awesome-copilot` | pytest mit Coverage ausführen und Lücken bis 100 % schließen | MIT |
| `systematic-debugging` | extern: `obra/superpowers` | Systematisches Vorgehen bei Bugs, Testfehlern und unerwartetem Verhalten | MIT |
| `vitest` | extern: `antfu/skills` | Vitest: Konfiguration, Mocking, Coverage, Filter, Fixtures | MIT |
| `writing-plans` | extern: `obra/superpowers` | Aus Spezifikation oder Anforderungen einen mehrstufigen Plan erstellen | MIT |

## Hinweise

- Nach der Installation prüfen, dass die Skills unter `.agents/skills/` liegen.
- Der installierte Stand ist in `skills-lock.json` gepinnt.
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
- Jeder installierte Skill steht mit Quelle und Version in `skills-lock.json`.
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
