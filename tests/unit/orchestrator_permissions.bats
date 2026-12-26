#!/usr/bin/env bats
# Linting: shellcheck tests/unit/orchestrator_permissions.bats
# Testing: bats tests/unit/orchestrator_permissions.bats
# Frameworks: bats, git, bash, awk, grep, python3
#
# TASK-95: Der Orchestrator darf backlog, scripts/backlog.sh und git log
# nutzen. Geprueft wird das Verhalten an der Schnittstelle:
#   1. scripts/backlog.sh existiert, ist ausfuehrbar, traegt den Pflicht-Header
#      und setzt `set -euo pipefail`.
#   2. Der Wrapper fuehrt die Backlog-CLI in der Git-Wurzel aus (Aufruf aus
#      einem Unterverzeichnis), reicht alle Argumente unveraendert durch und
#      gibt den Exit-Status der CLI weiter. Die CLI ist ein Shim im PATH
#      (backlog, npx und node protokollieren cwd und Argumente); es laeuft
#      keine echte Backlog-CLI.
#   3. opencode.jsonc erlaubt dem Orchestrator in bash und shell die Muster
#      fuer backlog, backlog.sh und git log; "*" bleibt deny, das breite
#      Muster "*git *" ist entfernt und "*codemap.mjs*" bleibt erhalten.
#   4. Die Plugin-Config .opencode/oh-my-opencode-slim.json setzt dieselbe
#      Schranke: agents.orchestrator.permission erlaubt in bash und shell
#      die verankerten Muster "backlog *", "*backlog.sh*" und "git log*"
#      (wie opencode.jsonc/AGENTS.md), "*" bleibt deny, "*git *" sowie die
#      unverankerten "*backlog *"/"*git log*" fehlen und "*codemap.mjs*"
#      bleibt erhalten; edit/write/apply_patch erlauben kein backlog
#      (Gegenprobe). Die Datei ist reines JSON und wird mit python3/json
#      gelesen.
# Jeder Wrapper-Fall laeuft in einem eigenen Fixture-Repository unter tmp/.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/backlog.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-orch-perm-XXXXXX")"
}

teardown() {
  rm -rf "$FIXTURE"
}

require_script() {
  [ -f "$SCRIPT" ] || { echo "FEHLER: scripts/backlog.sh fehlt." >&3; return 1; }
}

# make_fixture_repo: eigenes Git-Repository mit scripts/, backlog/ und einem
# Unterverzeichnis. Der Wrapper wird hineinkopiert, damit die Git-Wurzel des
# Aufrufs die Fixture ist und nicht das Projekt-Repository.
make_fixture_repo() {
  require_script
  REPO="$FIXTURE/repo"
  mkdir -p "$REPO/scripts" "$REPO/backlog" "$REPO/subdir"
  git -C "$REPO" init -q .
  cp "$SCRIPT" "$REPO/scripts/backlog.sh"
  SHIMS="$FIXTURE/shims"
  mkdir -p "$SHIMS"
  CALL_LOG="$FIXTURE/calls.log"
  : > "$CALL_LOG"
  local tool
  for tool in backlog npx node; do
    write_shim "$tool"
  done
}

# write_shim <name>: protokolliert Werkzeug, cwd und jedes Argument einzeln
# und beendet sich mit STUB_EXIT. Ein leerer Log bedeutet: keine CLI lief.
write_shim() {
  cat > "$SHIMS/$1" <<'SHIM'
#!/bin/sh
{
  printf 'tool=%s\n' "$(basename "$0")"
  printf 'cwd=%s\n' "$(pwd -P)"
  for a in "$@"; do printf 'arg=%s\n' "$a"; done
} >> "${CALL_LOG:?CALL_LOG fehlt}"
printf 'stub-cli ok\n'
exit "${STUB_EXIT:-0}"
SHIM
  chmod +x "$SHIMS/$1"
}

# run_wrapper <argumente...>: ruft den Wrapper aus dem Unterverzeichnis der
# Fixture auf; die CLI-Shims liegen vorne im PATH.
run_wrapper() {
  # Die Positionalparameter soll der innere Bash-Prozess expandieren.
  # shellcheck disable=SC2016
  run env \
    PATH="$SHIMS:$PATH" \
    CALL_LOG="$CALL_LOG" \
    STUB_EXIT="${STUB_EXIT:-0}" \
    bash -c 'cd "$1" && shift && "$@"' bash \
    "$REPO/subdir" "$REPO/scripts/backlog.sh" "$@"
}

assert_logged_line() {
  grep -qxF -- "$1" "$CALL_LOG" \
    || { echo "FEHLGESCHLAGEN: '$1' fehlt im CLI-Log. Protokolliert:" >&3; cat "$CALL_LOG" >&3; return 1; }
}

# extract_block <name>: gibt den Block "name": { ... } aus dem
# agent.orchestrator.permission-Teil von opencode.jsonc zeilenweise aus.
# Die Klammer-Tiefe grenzt den Orchestrator-Block ab (es gibt auch einen
# LSP-Server namens "bash") und beendet den Ziel-Block an seiner eigenen
# schliessenden Klammer. Tolerant gegen Leerzeichen vor ':' und '{'.
extract_block() {
  awk -v name="$1" '
    function braces(line,   n, i, c) {
      n = 0
      for (i = 1; i <= length(line); i++) {
        c = substr(line, i, 1)
        if (c == "{") n++
        else if (c == "}") n--
      }
      return n
    }
    !inorch && $0 ~ /"orchestrator"[[:space:]]*:[[:space:]]*[{]/ { inorch = 1; odepth = 0 }
    inorch {
      odepth += braces($0)
      if (!inblock && $0 ~ ("\"" name "\"[[:space:]]*:[[:space:]]*[{]")) { inblock = 1; bdepth = 0 }
      if (inblock) {
        print
        bdepth += braces($0)
        if (bdepth <= 0) exit
      }
      if (odepth <= 0) exit
    }
  ' "$ROOT/opencode.jsonc"
}

# assert_pattern <block> <muster-regex>: Muster muss im Block stehen.
assert_pattern() {
  printf '%s\n' "$1" | grep -Eq -- "$2" \
    || { echo "FEHLGESCHLAGEN: Muster '$2' fehlt im Block:" >&3; printf '%s\n' "$1" >&3; return 1; }
}

# assert_no_pattern <block> <muster-regex>: Muster darf NICHT im Block stehen
# (kein Rueckfall auf breite Git-Muster). Der Block muss vorher auf
# Nicht-Leere geprueft sein, sonst waere die Assertion vacuous.
assert_no_pattern() {
  if printf '%s\n' "$1" | grep -Eq -- "$2"; then
    echo "FEHLGESCHLAGEN: Muster '$2' darf nicht im Block stehen:" >&3
    printf '%s\n' "$1" >&3
    return 1
  fi
}

# plugin_value <block> <muster>: gibt den Wert eines Musters aus
# agents.orchestrator.permission.<block> der Plugin-Config aus. Reines JSON,
# daher python3/json statt Textmustern. Exit 4: Muster fehlt; Exit 3: Block
# ist keine Muster-Map; fehlende Datei/JSON-Fehler scheitern laut.
plugin_value() {
  python3 - "$ROOT/.opencode/oh-my-opencode-slim.json" "$1" "$2" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as fh:
    cfg = json.load(fh)
block = cfg["agents"]["orchestrator"]["permission"][sys.argv[2]]
if not isinstance(block, dict):
    sys.exit(3)
if sys.argv[3] not in block:
    sys.exit(4)
print(block[sys.argv[3]])
PY
}

# assert_plugin_pattern <block> <muster> <wert>: Muster muss mit diesem Wert
# in der Plugin-Config stehen.
assert_plugin_pattern() {
  run plugin_value "$1" "$2"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: Muster '$2' fehlt in agents.orchestrator.permission.$1 der Plugin-Config (exit $status)." >&3; return 1; }
  [ "$output" = "$3" ] \
    || { echo "FEHLER: '$2' in $1 ist '$output' statt '$3'." >&3; return 1; }
}

# assert_plugin_absent <block> <muster>: Muster darf in der Plugin-Config
# NICHT stehen. plugin_value meldet fehlendes Muster mit Exit 4; jeder andere
# Status (Muster vorhanden, Block kaputt, Datei fehlt) scheitert laut.
assert_plugin_absent() {
  run plugin_value "$1" "$2"
  [ "$status" -eq 4 ] \
    || { echo "FEHLER: Muster '$2' darf nicht in agents.orchestrator.permission.$1 stehen (exit $status, Wert: '$output')." >&3; return 1; }
}

# plugin_backlog_locked <block>: edit/write/apply_patch duerfen backlog nicht
# erlauben. "*" muss deny bleiben (sonst erlaubt der Default auch backlog),
# und kein allow-Muster darf backlog abdecken ("backlog" im Muster oder
# ein pauschales "**"). Ein skalares "deny" ist ebenfalls gesperrt.
plugin_backlog_locked() {
  python3 - "$ROOT/.opencode/oh-my-opencode-slim.json" "$1" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as fh:
    cfg = json.load(fh)
block = cfg["agents"]["orchestrator"]["permission"][sys.argv[2]]
if isinstance(block, str):
    sys.exit(0 if block == "deny" else 1)
if block.get("*") != "deny":
    print("Wildcard '*' ist nicht deny")
    sys.exit(1)
bad = [k for k, v in block.items()
       if v == "allow" and ("backlog" in k or k == "**")]
if bad:
    print("\n".join(bad))
    sys.exit(1)
PY
}

@test "TASK-95: scripts/backlog.sh existiert und ist ausfuehrbar" {
  [ -f "$SCRIPT" ] || { echo "FEHLER: scripts/backlog.sh fehlt." >&3; return 1; }
  [ -x "$SCRIPT" ] || { echo "FEHLER: scripts/backlog.sh ist nicht ausfuehrbar." >&3; return 1; }
}

@test "TASK-95: scripts/backlog.sh traegt den Pflicht-Header nach dem Shebang" {
  require_script
  local line1 line2 line3 line4
  line1="$(sed -n '1p' "$SCRIPT")"
  line2="$(sed -n '2p' "$SCRIPT")"
  line3="$(sed -n '3p' "$SCRIPT")"
  line4="$(sed -n '4p' "$SCRIPT")"
  [[ "$line1" == "#!"?* ]] || { echo "Shebang fehlt: $line1" >&3; return 1; }
  [[ "$line2" == "# Linting: "?* ]] || { echo "Zeile 2 ist kein Linting-Header: $line2" >&3; return 1; }
  [[ "$line3" == "# Testing: "?* ]] || { echo "Zeile 3 ist kein Testing-Header: $line3" >&3; return 1; }
  [[ "$line4" == "# Frameworks: "?* ]] || { echo "Zeile 4 ist kein Frameworks-Header: $line4" >&3; return 1; }
}

@test "TASK-95: scripts/backlog.sh setzt set -euo pipefail" {
  require_script
  grep -Eq '^[[:space:]]*set -euo pipefail' "$SCRIPT" \
    || { echo "FEHLER: 'set -euo pipefail' fehlt in scripts/backlog.sh." >&3; return 1; }
}

@test "TASK-95: Wrapper fuehrt die Backlog-CLI in der Git-Wurzel aus und reicht Argumente durch" {
  make_fixture_repo
  run_wrapper task edit TASK-1 --title "Hallo Welt" --plain
  [ "$status" -eq 0 ] || { echo "Exit $status, Ausgabe: $output" >&3; return 1; }
  # Die Shim-Ausgabe beweist, dass die CLI ueber den Shim lief.
  [[ "$output" == *"stub-cli ok"* ]] || { echo "CLI-Shim lief nicht: $output" >&3; return 1; }
  [ -s "$CALL_LOG" ] || { echo "FEHLER: keine CLI protokolliert." >&3; return 1; }
  local expected_root
  expected_root="$(cd "$REPO" && pwd -P)"
  assert_logged_line "cwd=$expected_root"
  local arg
  for arg in task edit TASK-1 --title "Hallo Welt" --plain; do
    assert_logged_line "arg=$arg"
  done
}

@test "TASK-95: Wrapper gibt den Exit-Status der Backlog-CLI weiter" {
  make_fixture_repo
  STUB_EXIT=42
  run_wrapper task list --plain
  [ "$status" -eq 42 ] || { echo "Exit $status statt 42, Ausgabe: $output" >&3; return 1; }
}

@test "TASK-95: opencode.jsonc bash-Block erlaubt backlog, backlog.sh und git log; * bleibt deny" {
  local block
  block="$(extract_block bash)"
  [ -n "$block" ] || { echo "FEHLER: bash-Block fehlt in opencode.jsonc." >&3; return 1; }
  assert_pattern "$block" '"\*"[[:space:]]*:[[:space:]]*"deny"'
  assert_pattern "$block" '"backlog \*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"\*backlog\.sh\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"git log\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"\*codemap\.mjs\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_no_pattern "$block" '"\*git \*"[[:space:]]*:'
}

@test "TASK-95: opencode.jsonc shell-Block erlaubt backlog, backlog.sh und git log; * bleibt deny" {
  local block
  block="$(extract_block shell)"
  [ -n "$block" ] || { echo "FEHLER: shell-Block fehlt in opencode.jsonc." >&3; return 1; }
  assert_pattern "$block" '"\*"[[:space:]]*:[[:space:]]*"deny"'
  assert_pattern "$block" '"backlog \*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"\*backlog\.sh\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"git log\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_pattern "$block" '"\*codemap\.mjs\*"[[:space:]]*:[[:space:]]*"allow"'
  assert_no_pattern "$block" '"\*git \*"[[:space:]]*:'
}

@test "TASK-95: Plugin-Config bash erlaubt backlog *, *backlog.sh* und git log* verankert; * bleibt deny" {
  assert_plugin_pattern bash "*" "deny"
  assert_plugin_pattern bash "backlog *" "allow"
  assert_plugin_pattern bash "*backlog.sh*" "allow"
  assert_plugin_pattern bash "git log*" "allow"
  assert_plugin_pattern bash "*codemap.mjs*" "allow"
  assert_plugin_absent bash "*git *"
  # Regressionsschutz: keine unverankerten Muster mit fuehrendem '*'
  # (opencode.jsonc/AGENTS.md geben die verankerte Form vor).
  assert_plugin_absent bash "*backlog *"
  assert_plugin_absent bash "*git log*"
}

@test "TASK-95: Plugin-Config shell erlaubt backlog *, *backlog.sh* und git log* verankert; * bleibt deny" {
  assert_plugin_pattern shell "*" "deny"
  assert_plugin_pattern shell "backlog *" "allow"
  assert_plugin_pattern shell "*backlog.sh*" "allow"
  assert_plugin_pattern shell "git log*" "allow"
  assert_plugin_pattern shell "*codemap.mjs*" "allow"
  assert_plugin_absent shell "*git *"
  assert_plugin_absent shell "*backlog *"
  assert_plugin_absent shell "*git log*"
}

@test "TASK-95: Plugin-Config edit/write/apply_patch erlauben kein backlog" {
  local tool
  for tool in edit write apply_patch; do
    run plugin_backlog_locked "$tool"
    [ "$status" -eq 0 ] \
      || { echo "FEHLER: $tool erlaubt backlog in der Plugin-Config: $output" >&3; return 1; }
  done
}
