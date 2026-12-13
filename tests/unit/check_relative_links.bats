#!/usr/bin/env bats
# Linting: shellcheck tests/unit/check_relative_links.bats
# Testing: bats tests/unit/check_relative_links.bats
# Frameworks: bats, git, python3
#
# F-27: Regressionstests fuer scripts/check-relative-links.py.
# Geprueft werden ein gebrochener relativer Link, ein gueltiger Link,
# Fragment/Query-Ziele und der Ausschluss von .agents/.
# Jeder Fall laeuft in einem eigenen Fixture-Repository unter tmp/.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/check-relative-links.py"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-links-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
}

teardown() {
  cd "$ROOT" || return 1
  rm -rf "$FIXTURE"
}

# add_file <pfad> <inhalt>: legt eine versionierte Markdown-Datei an.
add_file() {
  local path="$1" content="$2"
  mkdir -p "$(dirname "$path")"
  printf '%s' "$content" > "$path"
  git add "$path"
}

@test "F-27: gebrochener relativer Link scheitert mit Exit 1" {
  add_file docs/a.md '[x](missing.md)
'
  run python3 "$SCRIPT"
  [ "$status" -eq 1 ]
  [[ "$output" == *"FEHLER: gebrochener relativer Link: docs/a.md: missing.md"* ]]
}

@test "F-27: gueltiger relativer Link besteht" {
  add_file docs/a.md '[x](b.md)
'
  add_file docs/b.md '# b
'
  run python3 "$SCRIPT"
  [ "$status" -eq 0 ]
  [[ "$output" == *"1 Links geprueft, 0 gebrochen."* ]]
}

@test "F-27: Fragment und Query werden vor der Pruefung abgetrennt" {
  add_file docs/a.md '[anchor](#abschnitt)
[query](b.md?x=1)
[fragment](b.md#teil)
'
  add_file docs/b.md '# b
'
  run python3 "$SCRIPT"
  [ "$status" -eq 0 ]
  [[ "$output" == *"2 Links geprueft, 0 gebrochen."* ]]
}

@test "F-27: .agents/ ist ausgeschlossen" {
  add_file .agents/vendored/skill.md '[x](does-not-exist.md)
'
  run python3 "$SCRIPT"
  [ "$status" -eq 0 ]
  [[ "$output" == *"0 Links geprueft, 0 gebrochen."* ]]
}
