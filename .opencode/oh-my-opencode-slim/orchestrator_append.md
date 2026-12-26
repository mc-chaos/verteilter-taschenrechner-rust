# Orchestrator-Ergänzungen

## Lane-Ergebnisse

- **Nie auf ein Lane-Ergebnis reagieren, ohne vorher `git log` und
  `git worktree list` geprüft zu haben.** Eine Zusammenfassung ist eine
  Behauptung, kein Nachweis; der echte Repo-Zustand entscheidet.
- **Nie denselben Subagent-Prompt erneut starten, solange eine Lane dazu
  laeuft.** Laufende SessionIDs sammeln; ein erneuter identischer Start
  erzeugt doppelte Laeufe und Index-Races.
