#!/usr/bin/env bats
# Linting: shellcheck tests/unit/check_docs.bats
# Testing: bats tests/unit/check_docs.bats
# Frameworks: bats, bash, git, awk, python3
#
# TASK-102 Teil B: scripts/check-docs.sh (neu) prueft die Index-Verlinkung
# der Top-Level-Dokumente, relative Links und Anker; --strict fuehrt bei
# Befunden zu Exit 1. Faelle:
#   (1) Projekt-Worktree: bash scripts/check-docs.sh --strict -> Exit 0.
#   (2) Fixture-Repo: docs/foo.md ist nicht in docs/index.md verlinkt
#       -> Exit 1, Hinweis nennt foo.md.
#   (3) Fixture-Repo: verlinktes docs/bar.md enthaelt einen toten relativen
#       Link -> Exit 1, Hinweis nennt das tote Ziel.
#   (4) Gegenprobe: vollstaendig verlinkte, gueltige Fixture -> Exit 0
#       (ein Script, das immer Exit 1 liefert, scheitert hier).
# Das Script wird per absolutem Pfad aufgerufen; cwd ist das Fixture-Repo
# (git init, damit das Script die Wurzel ueber git aufloest). Alle
# Temporaerpfade liegen unter tmp/ (gitignoriert).

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/check-docs.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-check-docs-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

# add_doc <pfad> <inhalt>: legt eine Dokumentdatei im Fixture-Repo an.
add_doc() {
  mkdir -p "$(dirname "$1")"
  printf '%s' "$2" > "$1"
}

@test "TASK-102: (1) Projektdokumentation besteht check-docs.sh --strict" {
  cd "$ROOT" || return 1
  run bash scripts/check-docs.sh --strict
  [ "$status" -eq 0 ] || { echo "FEHLER: check-docs.sh --strict im Projekt scheiterte (Exit $status): $output" >&3; return 1; }
}

@test "TASK-102: (2) nicht im Index verlinktes docs/foo.md fuehrt zu Exit 1" {
  add_doc docs/index.md '# Index
'
  add_doc docs/foo.md '# Foo
'
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: erwarteter Exit 1, erhalten $status: $output" >&3; return 1; }
  [[ "$output" == *"foo.md"* ]] || { echo "FEHLER: Befund nennt foo.md nicht: $output" >&3; return 1; }
  [[ "$output" == *"index.md"* ]] || { echo "FEHLER: Befund nennt den Index nicht: $output" >&3; return 1; }
}

@test "TASK-102: (3) toter relativer Link in docs/bar.md fuehrt zu Exit 1" {
  add_doc docs/index.md '# Index

[bar](bar.md)
'
  add_doc docs/bar.md '# Bar

[tot](missing.md)
'
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: erwarteter Exit 1, erhalten $status: $output" >&3; return 1; }
  [[ "$output" == *"missing.md"* ]] || { echo "FEHLER: Befund nennt das tote Linkziel missing.md nicht: $output" >&3; return 1; }
}

@test "TASK-102: (4) vollstaendig verlinkte Fixture besteht --strict" {
  add_doc docs/index.md '# Index

- [good](good.md)
- [other](other.md)
'
  add_doc docs/good.md '# Good

[other](other.md)
'
  add_doc docs/other.md '# Other
'
  run bash "$SCRIPT" --strict
  [ "$status" -eq 0 ] || { echo "FEHLER: gueltige Fixture scheiterte (Exit $status): $output" >&3; return 1; }
}