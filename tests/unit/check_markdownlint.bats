#!/usr/bin/env bats
# Linting: shellcheck tests/unit/check_markdownlint.bats
# Testing: bats tests/unit/check_markdownlint.bats
# Frameworks: bats, git, markdownlint
#
# F-26: Regressionstests fuer scripts/check-markdownlint.sh.
# Geprueft werden die Baseline-Obergrenze (ein neuer Befund laesst den Lauf
# fehlschlagen), die leere Dateiliste und ein Fehler von `git ls-files`.
# Jeder Fall laeuft in einem eigenen Fixture-Repository unter tmp/.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/check-markdownlint.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-markdownlint-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  # Nur MD013 aktiv: Die Fixtures erzeugen ausschliesslich Zeilenlaengen.
  printf 'default: false\nMD013:\n  line_length: 80\n' > .markdownlint.yaml
}

teardown() {
  cd "$ROOT" || return 1
  rm -rf "$FIXTURE"
}

# write_long_lines <anzahl> <datei>: erzeugt <anzahl> MD013-Befunde.
write_long_lines() {
  local count="$1" file="$2" i
  : > "$file"
  for i in $(seq 1 "$count"); do
    printf 'line %s %s\n' "$i" \
      "$(printf 'word %.0s' $(seq 1 30))" >> "$file"
  done
}

@test "F-26: Baseline ist Obergrenze, ein neuer Befund scheitert" {
  # Baseline 0: eine getrackte Datei ohne Verstoss bleibt gruen.
  printf 'kurz\n' > clean.md
  git add clean.md
  run bash "$SCRIPT"
  [ "$status" -eq 0 ]
  [[ "$output" == *"markdownlint: 0 Befunde (Baseline 0)."* ]]

  # Ein einziger neuer Befund ueberschreitet die Obergrenze.
  write_long_lines 1 b.md
  git add b.md
  run bash "$SCRIPT"
  [ "$status" -eq 1 ]
  [[ "$output" == *"MD013"* ]]
  [[ "$output" == *"Baseline ist 0."* ]]
}

@test "F-26: leere Dateiliste scheitert mit Exit 1" {
  run bash "$SCRIPT"
  [ "$status" -eq 1 ]
  [[ "$output" == *"keine Markdown-Dateien gefunden"* ]]
}

@test "F-26: Fehler von git ls-files scheitert mit Exit 1" {
  printf 'kaputt\n' > corrupt-index
  run env GIT_INDEX_FILE="$FIXTURE/corrupt-index" bash "$SCRIPT"
  [ "$status" -eq 1 ]
  [[ "$output" == *"git ls-files ist fehlgeschlagen"* ]]
}
