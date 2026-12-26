#!/usr/bin/env bash
# Linting: shellcheck scripts/backlog.sh
# Testing: bats tests/unit/orchestrator_permissions.bats
# Frameworks: git, bash, backlog.md
#
# Fuehrt die Backlog-CLI immer in der Git-Wurzel aus und reicht alle
# Argumente unveraendert durch; der Exit-Status der CLI wird weitergegeben
# (exec). Die CLI wird in dieser Reihenfolge aufgeloest, ohne stillen
# Fallback:
#   1. `backlog` im PATH.
#   2. Host-CLI unter der unten dokumentierten absoluten Node-Modul-Pfad
#      (nur wenn `node` im PATH ist). Absoluter Pfad ausnahmsweise, weil
#      diese Installation ausserhalb des Projekts liegt und nicht portabel
#      ist.
#   3. `npx --no-install backlog`.
#   4. Sonst: Fehlermeldung auf stderr und Exit != 0.

set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

if command -v backlog >/dev/null 2>&1; then
  exec backlog "$@"
fi

# Host-CLI des Rechners (nicht portabel, deshalb nur als dokumentierter
# Fallback; die Tests legen stattdessen einen backlog-Shim in den PATH).
host_cli="/home/sbrechmann/.nvm/versions/node/v24.23.0/lib/node_modules/backlog.md/cli.js"
if [ -f "$host_cli" ] && command -v node >/dev/null 2>&1; then
  exec node "$host_cli" "$@"
fi

if command -v npx >/dev/null 2>&1; then
  exec npx --no-install backlog "$@"
fi

echo "FEHLER: Backlog-CLI nicht gefunden (backlog, node-Host-CLI oder npx erforderlich)." >&2
exit 1
