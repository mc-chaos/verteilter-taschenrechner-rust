#!/usr/bin/env bats
# Linting: shellcheck tests/unit/orchestrator_permissions.bats
# Testing: bats tests/unit/orchestrator_permissions.bats
# Frameworks: bats, git, bash, grep, python3
#
# TASK-95/TASK-97: Der Orchestrator darf backlog, scripts/backlog.sh und git log
# nutzen. Geprueft wird das Verhalten an der Schnittstelle:
#   1. scripts/backlog.sh existiert, ist ausfuehrbar, traegt den Pflicht-Header
#      und setzt `set -euo pipefail`.
#   2. Der Wrapper fuehrt die Backlog-CLI in der Git-Wurzel aus (Aufruf aus
#      einem Unterverzeichnis), reicht alle Argumente unveraendert durch und
#      gibt den Exit-Status der CLI weiter. Die CLI ist ein Shim im PATH
#      (backlog, npx und node protokollieren cwd und Argumente); es laeuft
#      keine echte Backlog-CLI.
#   3. TASK-97: opencode.jsonc traegt die Permissions nativ als
#      agents.orchestrator.permissions (Array aus {action, resource, effect}).
#      bash und shell erlauben die verankerten Muster "backlog *",
#      "*backlog.sh*", "git log*" und "*codemap.mjs*"; "*" bleibt deny. Die
#      unverankerten/breiten Muster "*git *", "*backlog *", "*git log*" sind
#      nicht allow. edit erlaubt AGENTS.md und die Codemap-Pfade,
#      write/apply_patch nur AGENTS.md (Codemap gab es dort nie); "*" bleibt
#      deny und backlog ist nicht erlaubt.
#   4. TASK-97: Das alte top-level "agent"-Objekt in opencode.jsonc ist
#      entfernt; agents.orchestrator in .opencode/oh-my-opencode-slim.json
#      hat keinen "permission"-Schluessel mehr (Migration nach nativ).
# Die JSONC-Datei wird mit einem Kommentar-Stripper gelesen, der Strings
# respektiert; es laeuft keine opencode-Binary (CI: nur python3/jq/bats).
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

# native_effect <agent> <action> <resource>: gibt den effect des Eintrags
# {action, resource} aus agents.<agent>.permissions in opencode.jsonc aus.
# Exit 0: Eintrag gefunden; Exit 4: Eintrag fehlt; Exit 3: agents/Agent/
# permissions fehlt oder ist kein Array (nicht migriert -> scheitert laut).
native_effect() {
  python3 - "$ROOT/opencode.jsonc" "$1" "$2" "$3" <<'PY'
import json, sys

def load_jsonc(path):
    src = open(path, encoding="utf-8").read()
    out = []
    i = 0
    instr = False
    while i < len(src):
        c = src[i]
        if instr:
            out.append(c)
            if c == "\\":
                out.append(src[i + 1]); i += 2; continue
            if c == '"':
                instr = False
            i += 1; continue
        if c == '"':
            instr = True; out.append(c); i += 1; continue
        if src.startswith("//", i):
            j = src.find("\n", i); i = len(src) if j < 0 else j; continue
        if src.startswith("/*", i):
            j = src.find("*/", i + 2); i = len(src) if j < 0 else j + 2; continue
        out.append(c); i += 1
    return json.loads("".join(out))

cfg = load_jsonc(sys.argv[1])
agents = cfg.get("agents")
if not isinstance(agents, dict):
    sys.exit(3)
agent = agents.get(sys.argv[2])
if not isinstance(agent, dict):
    sys.exit(3)
perms = agent.get("permissions")
if not isinstance(perms, list):
    sys.exit(3)
for entry in perms:
    if isinstance(entry, dict) and entry.get("action") == sys.argv[3] and entry.get("resource") == sys.argv[4]:
        print(entry.get("effect"))
        sys.exit(0)
sys.exit(4)
PY
}

# assert_native_pattern <agent> <action> <resource> <effect>: Eintrag muss mit
# diesem effect vorhanden sein.
assert_native_pattern() {
  run native_effect "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: Eintrag action='$2' resource='$3' fehlt in agents.$1.permissions (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: agents.$1.permissions action='$2' resource='$3' ist '$output' statt '$4'." >&3; return 1; }
}

# native_no_allow <agent> <action> <resource>: das Array muss existieren und
# darf fuer (action, resource) KEIN allow enthalten. Exit 3 wenn nicht
# migriert (kein vacuous green), Exit 1 wenn allow vorhanden, Exit 0 ok.
native_no_allow() {
  python3 - "$ROOT/opencode.jsonc" "$1" "$2" "$3" <<'PY'
import json, sys

def load_jsonc(path):
    src = open(path, encoding="utf-8").read()
    out = []; i = 0; instr = False
    while i < len(src):
        c = src[i]
        if instr:
            out.append(c)
            if c == "\\":
                out.append(src[i + 1]); i += 2; continue
            if c == '"':
                instr = False
            i += 1; continue
        if c == '"':
            instr = True; out.append(c); i += 1; continue
        if src.startswith("//", i):
            j = src.find("\n", i); i = len(src) if j < 0 else j; continue
        if src.startswith("/*", i):
            j = src.find("*/", i + 2); i = len(src) if j < 0 else j + 2; continue
        out.append(c); i += 1
    return json.loads("".join(out))

cfg = load_jsonc(sys.argv[1])
agents = cfg.get("agents")
if not isinstance(agents, dict):
    sys.exit(3)
agent = agents.get(sys.argv[2])
if not isinstance(agent, dict):
    sys.exit(3)
perms = agent.get("permissions")
if not isinstance(perms, list):
    sys.exit(3)
for entry in perms:
    if isinstance(entry, dict) and entry.get("action") == sys.argv[3] \
       and entry.get("resource") == sys.argv[4] and entry.get("effect") == "allow":
        sys.exit(1)
sys.exit(0)
PY
}

# assert_native_absent <agent> <action> <resource>: Array existiert und das
# Muster ist nicht allow.
assert_native_absent() {
  run native_no_allow "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: agents.$1.permissions erlaubt action='$2' resource='$3' (exit $status)." >&3; return 1; }
}

# native_backlog_locked <action>: edit/write/apply_patch duerfen backlog nicht
# erlauben. "*" muss deny sein und kein allow-Muster darf backlog abdecken
# ("backlog" im Muster oder pauschales "*"/"**"). Exit 3 wenn nicht migriert.
native_backlog_locked() {
  python3 - "$ROOT/opencode.jsonc" "$1" <<'PY'
import json, sys

def load_jsonc(path):
    src = open(path, encoding="utf-8").read()
    out = []; i = 0; instr = False
    while i < len(src):
        c = src[i]
        if instr:
            out.append(c)
            if c == "\\":
                out.append(src[i + 1]); i += 2; continue
            if c == '"':
                instr = False
            i += 1; continue
        if c == '"':
            instr = True; out.append(c); i += 1; continue
        if src.startswith("//", i):
            j = src.find("\n", i); i = len(src) if j < 0 else j; continue
        if src.startswith("/*", i):
            j = src.find("*/", i + 2); i = len(src) if j < 0 else j + 2; continue
        out.append(c); i += 1
    return json.loads("".join(out))

cfg = load_jsonc(sys.argv[1])
perms = cfg.get("agents", {}).get("orchestrator", {}).get("permissions")
if not isinstance(perms, list):
    sys.exit(3)
action = sys.argv[2]
entries = [e for e in perms if isinstance(e, dict) and e.get("action") == action]
if not any(e.get("resource") == "*" and e.get("effect") == "deny" for e in entries):
    print(f"{action}: Wildcard '*' ist nicht deny")
    sys.exit(1)
bad = [e.get("resource") for e in entries
       if e.get("effect") == "allow"
       and ("backlog" in str(e.get("resource")) or e.get("resource") in ("*", "**"))]
if bad:
    print(f"{action}: " + ", ".join(map(str, bad)))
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

@test "TASK-97: opencode.jsonc bash erlaubt backlog *, *backlog.sh*, git log*, *codemap.mjs*; * bleibt deny" {
  assert_native_pattern orchestrator bash "*" "deny"
  assert_native_pattern orchestrator bash "backlog *" "allow"
  assert_native_pattern orchestrator bash "*backlog.sh*" "allow"
  assert_native_pattern orchestrator bash "git log*" "allow"
  assert_native_pattern orchestrator bash "*codemap.mjs*" "allow"
  assert_native_absent orchestrator bash "*git *"
  assert_native_absent orchestrator bash "*backlog *"
  assert_native_absent orchestrator bash "*git log*"
}

@test "TASK-97: opencode.jsonc shell erlaubt backlog *, *backlog.sh*, git log*, *codemap.mjs*; * bleibt deny" {
  assert_native_pattern orchestrator shell "*" "deny"
  assert_native_pattern orchestrator shell "backlog *" "allow"
  assert_native_pattern orchestrator shell "*backlog.sh*" "allow"
  assert_native_pattern orchestrator shell "git log*" "allow"
  assert_native_pattern orchestrator shell "*codemap.mjs*" "allow"
  assert_native_absent orchestrator shell "*git *"
  assert_native_absent orchestrator shell "*backlog *"
  assert_native_absent orchestrator shell "*git log*"
}

@test "TASK-97: opencode.jsonc edit erlaubt AGENTS.md und Codemap; write/apply_patch nur AGENTS.md; * deny, kein backlog" {
  local tool
  for tool in edit write apply_patch; do
    assert_native_pattern orchestrator "$tool" "*" "deny"
    assert_native_pattern orchestrator "$tool" "AGENTS.md" "allow"
    run native_backlog_locked "$tool"
    [ "$status" -eq 0 ] \
      || { echo "FEHLER: $tool erlaubt backlog oder '*' ist nicht deny: $output" >&3; return 1; }
  done
  # Codemap-Allows gab es in der 12:27-Baseline nur fuer edit (dazu bash/shell
  # "*codemap.mjs*"); write und apply_patch hatten sie nie.
  assert_native_pattern orchestrator edit ".slim/codemap.json" "allow"
  assert_native_pattern orchestrator edit "codemap.md" "allow"
  assert_native_pattern orchestrator edit "*/codemap.md" "allow"
  # Gegenprobe nicht-vakuum: write/apply_patch duerfen die Codemap-Pfade nicht
  # erlauben (die Baseline hat dort keine Eintraege).
  local pattern
  for tool in write apply_patch; do
    for pattern in ".slim/codemap.json" "codemap.md" "*/codemap.md"; do
      assert_native_absent orchestrator "$tool" "$pattern"
    done
  done
}

@test "TASK-97: opencode.jsonc hat kein top-level agent-Objekt mehr" {
  run python3 - "$ROOT/opencode.jsonc" <<'PY'
import json, sys
src = open(sys.argv[1], encoding="utf-8").read()
out = []; i = 0; instr = False
while i < len(src):
    c = src[i]
    if instr:
        out.append(c)
        if c == "\\":
            out.append(src[i + 1]); i += 2; continue
        if c == '"':
            instr = False
        i += 1; continue
    if c == '"':
        instr = True; out.append(c); i += 1; continue
    if src.startswith("//", i):
        j = src.find("\n", i); i = len(src) if j < 0 else j; continue
    if src.startswith("/*", i):
        j = src.find("*/", i + 2); i = len(src) if j < 0 else j + 2; continue
    out.append(c); i += 1
cfg = json.loads("".join(out))
sys.exit(1 if "agent" in cfg else 0)
PY
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: opencode.jsonc hat noch ein top-level 'agent'-Objekt (exit $status)." >&3; return 1; }
}

@test "TASK-97: Plugin-Config agents.orchestrator hat keinen permission-Schluessel mehr" {
  run python3 - "$ROOT/.opencode/oh-my-opencode-slim.json" <<'PY'
import json, sys
cfg = json.load(open(sys.argv[1], encoding="utf-8"))
agent = cfg.get("agents", {}).get("orchestrator")
if not isinstance(agent, dict):
    sys.exit(2)
sys.exit(1 if "permission" in agent else 0)
PY
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: agents.orchestrator hat noch 'permission' (exit $status)." >&3; return 1; }
}
