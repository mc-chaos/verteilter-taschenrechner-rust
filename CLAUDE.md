# CLAUDE.md

Dieses Projekt wird über eine zentrale Anweisungsdatei gesteuert:
**[AGENTS.md](AGENTS.md)**.

Bitte lies zuerst `AGENTS.md` und befolge alle dort definierten Regeln. Besonders
wichtig:

- Jede Arbeit in einem eigenen Feature-Branch; Merge nach `main`
  lokal mit `git merge --no-ff` nach grünen Gates, Veröffentlichung
  nach GitHub per Pull Request (Remote `upstream`).
- Direkte Pushes auf `main` sind nicht erlaubt (zusätzlich durch den
  `pre-push`-Hook blockiert).
- Agents und Agent Skills nur unter `.agents/` ablegen (siehe `AGENTS.md`,
  Abschnitt 3).
- LLM-spezifische Konfiguration (`.claude/`, `.opencode/`) bleibt lokal und ist
  in `.gitignore` eingetragen.

`AGENTS.md` ist die **Single Source of Truth**. Diese Datei ist bewusst ein
schlanker Einstiegspunkt für Claude und dupliziert keine Regeln.
