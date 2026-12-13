#!/usr/bin/env bats
# Linting: shellcheck tests/unit/run_e2e.bats
# Testing: bats tests/unit/run_e2e.bats
# Frameworks: bats, grep
#
# TASK-8 (M7): E2E-Werkzeugvertrag.
# Vertrag: docs/SPECS.md §9 (run-e2e.sh: Stack starten, Playwright ausführen,
# per EXIT-Trap abbauen; `--keep-up` lässt den Stack stehen), docs/testing.md
# (End-to-End-Tests über scripts/run-e2e.sh).

setup() {
  load compose_helpers
  setup_compose_paths
  RUN_E2E="$ROOT/scripts/run-e2e.sh"
}

@test "M7: run-e2e.sh bietet das dokumentierte --keep-up an" {
  required_file "$RUN_E2E" || return 1
  [ -x "$RUN_E2E" ] || { fail "run-e2e.sh ist nicht ausführbar"; return 1; }
  # --help beendet sich vor jedem Stack-Zugriff; es wird nichts gestartet.
  run bash "$RUN_E2E" --help
  [ "$status" -eq 0 ] || { fail "--help endete mit $status: $output"; return 1; }
  grep -qF -- '--keep-up' <<<"$output" \
    || { fail "Die Hilfe nennt --keep-up nicht: $output"; return 1; }
}
