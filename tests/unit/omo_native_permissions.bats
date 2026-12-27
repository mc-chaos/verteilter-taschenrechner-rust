#!/usr/bin/env bats
# Linting: shellcheck tests/unit/omo_native_permissions.bats
# Testing: bats tests/unit/omo_native_permissions.bats
# Frameworks: bats, bash, python3
#
# TASK-97: Migrations-Invarianten fuer die Verlagerung der pro-Agent-Permissions
# von .opencode/oh-my-opencode-slim.json (agents.<id>.permission, Objekt) nach
# natives opencode.jsonc (agents.<id>.permissions, Array aus
# {action, resource, effect}) fuer OMO-Plugin 3.0.11. Geprueft wird:
#   (a) Plugin-Config bleibt gueltiges JSON; die 8 Agenten bleiben erhalten und
#       keiner hat mehr "permission"; uebrige Schluessel (presets, preset,
#       skills_add, prompt) bleiben vorhanden.
#   (b) opencode.jsonc (JSONC) hat top-level "agents" mit den 8 Agenten, jeder
#       mit nicht-leerem "permissions"-Array; kein top-level "agent" mehr.
#   (c) Jeder Eintrag aller 8 Arrays hat exakt die Keys action/resource/effect;
#       effect in {allow, deny, ask}; action/resource nicht-leere Strings.
#   (d) Stichproben der Muster: warden edit/write opencode.jsonc allow,
#       chronicler/documenter edit docs/** allow, fast-generic bash/shell allow,
#       judge bash "git commit*" deny.
# Die JSONC-Datei wird mit einem Kommentar-Stripper gelesen, der Strings
# respektiert. Es laeuft keine opencode-Binary (CI: nur python3/jq/bats).
# Alle Pruefungen sind nicht-vakuum: fehlende/leere Liste, falscher Key oder
# alte Config liefern rot.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  PLUGIN="$ROOT/.opencode/oh-my-opencode-slim.json"
  JSONC="$ROOT/opencode.jsonc"
}

# native_effect <agent> <action> <resource>: effect aus agents.<agent>.permissions.
# Exit 0 gefunden, 4 fehlt, 3 nicht migriert.
native_effect() {
  python3 - "$JSONC" "$1" "$2" "$3" <<'PY'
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
    if isinstance(entry, dict) and entry.get("action") == sys.argv[3] and entry.get("resource") == sys.argv[4]:
        print(entry.get("effect"))
        sys.exit(0)
sys.exit(4)
PY
}

assert_native_pattern() {
  run native_effect "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: Eintrag action='$2' resource='$3' fehlt in agents.$1.permissions (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: agents.$1.permissions action='$2' resource='$3' ist '$output' statt '$4'." >&3; return 1; }
}

@test "TASK-97: Plugin-Config bleibt gueltig, 8 Agenten ohne permission, uebrige Schluessel erhalten" {
  run python3 - "$PLUGIN" <<'PY'
import json, sys
cfg = json.load(open(sys.argv[1], encoding="utf-8"))
agents = cfg.get("agents")
if not isinstance(agents, dict):
    print("agents fehlt"); sys.exit(1)
expected = {"judge", "orchestrator", "smith", "prover", "warden",
            "chronicler", "documenter", "fast-generic"}
missing = expected - set(agents)
if missing:
    print("Agenten fehlen: " + ", ".join(sorted(missing))); sys.exit(1)
still = [a for a in expected if "permission" in agents[a]]
if still:
    print("permission noch vorhanden: " + ", ".join(sorted(still))); sys.exit(1)
if not cfg.get("presets"):
    print("presets fehlt/leer"); sys.exit(1)
if "preset" not in cfg:
    print("preset fehlt"); sys.exit(1)
if "skills_add" not in agents["orchestrator"]:
    print("orchestrator.skills_add fehlt"); sys.exit(1)
if "prompt" not in agents["smith"]:
    print("smith.prompt fehlt"); sys.exit(1)
sys.exit(0)
PY
  [ "$status" -eq 0 ] || { echo "FEHLER: Plugin-Config-Invariante verletzt: $output" >&3; return 1; }
}

@test "TASK-97: opencode.jsonc hat agents mit 8 nicht-leeren permissions-Arrays und kein agent-Objekt" {
  run python3 - "$JSONC" <<'PY'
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
if "agent" in cfg:
    print("top-level 'agent' noch vorhanden"); sys.exit(1)
agents = cfg.get("agents")
if not isinstance(agents, dict):
    print("top-level 'agents' fehlt"); sys.exit(1)
expected = {"judge", "orchestrator", "smith", "prover", "warden",
            "chronicler", "documenter", "fast-generic"}
missing = expected - set(agents)
if missing:
    print("Agenten fehlen: " + ", ".join(sorted(missing))); sys.exit(1)
for a in sorted(expected):
    perms = agents[a].get("permissions")
    if not isinstance(perms, list) or not perms:
        print(f"{a}: permissions fehlt/leer"); sys.exit(1)
sys.exit(0)
PY
  [ "$status" -eq 0 ] || { echo "FEHLER: opencode.jsonc-Struktur verletzt: $output" >&3; return 1; }
}

@test "TASK-97: jeder Permission-Eintrag hat exakt action/resource/effect mit gueltigen Werten" {
  run python3 - "$JSONC" <<'PY'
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
    print("agents fehlt"); sys.exit(1)
expected = {"judge", "orchestrator", "smith", "prover", "warden",
            "chronicler", "documenter", "fast-generic"}
problems = []
for a in sorted(expected):
    perms = agents.get(a, {}).get("permissions")
    if not isinstance(perms, list) or not perms:
        problems.append(f"{a}: permissions fehlt/leer"); continue
    for n, e in enumerate(perms):
        if not isinstance(e, dict):
            problems.append(f"{a}[{n}]: kein Objekt"); continue
        if set(e) != {"action", "resource", "effect"}:
            problems.append(f"{a}[{n}]: Keys {sorted(e)} != action/resource/effect"); continue
        if not isinstance(e["action"], str) or not e["action"].strip():
            problems.append(f"{a}[{n}]: action leer/kein String")
        if not isinstance(e["resource"], str) or not e["resource"].strip():
            problems.append(f"{a}[{n}]: resource leer/kein String")
        if e["effect"] not in ("allow", "deny", "ask"):
            problems.append(f"{a}[{n}]: effect '{e['effect']}' ungueltig")
if problems:
    print("\n".join(problems)); sys.exit(1)
sys.exit(0)
PY
  [ "$status" -eq 0 ] || { echo "FEHLER: Permission-Eintraege ungueltig: $output" >&3; return 1; }
}

@test "TASK-97: Stichprobe warden edit/write erlaubt opencode.jsonc" {
  assert_native_pattern warden edit "opencode.jsonc" "allow"
  assert_native_pattern warden write "opencode.jsonc" "allow"
}

@test "TASK-97: Stichprobe chronicler/documenter edit erlaubt docs/**" {
  assert_native_pattern chronicler edit "docs/**" "allow"
  assert_native_pattern documenter edit "docs/**" "allow"
}

@test "TASK-97: Stichprobe fast-generic bash/shell allow" {
  assert_native_pattern fast-generic bash "*" "allow"
  assert_native_pattern fast-generic shell "*" "allow"
}

@test "TASK-97: Stichprobe judge bash git commit* deny" {
  assert_native_pattern judge bash "git commit*" "deny"
}

# native_effective <agent> <action> <path>: effektive Last-Match-Entscheidung
# fuer einen konkreten Pfad/Befehl. action- und resource-Muster werden mit
# fnmatch gematcht; der letzte Treffer in Array-Reihenfolge gewinnt, Default
# deny. Vorgelagerte "*"-allow-Eintraege werden so von spaeteren "*"-deny-
# Regeln ueberstimmt (last match wins). Exit 3 nicht migriert (nicht vakuum).
native_effective() {
  python3 - "$JSONC" "$1" "$2" "$3" <<'PY'
import json, sys, fnmatch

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
perms = cfg.get("agents", {}).get(sys.argv[2], {}).get("permissions")
if not isinstance(perms, list):
    sys.exit(3)
action, path = sys.argv[3], sys.argv[4]
decision = "deny"
for e in perms:
    if not isinstance(e, dict):
        continue
    if fnmatch.fnmatchcase(action, str(e.get("action"))) \
       and fnmatch.fnmatchcase(path, str(e.get("resource"))):
        decision = e.get("effect")
print(decision)
sys.exit(0)
PY
}

# assert_effective <agent> <action> <path> <expected>: die effektive
# Last-Match-Entscheidung muss exakt expected sein.
assert_effective() {
  run native_effective "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: agents.$1.permissions nicht migriert (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: agents.$1 $2 $3 effektiv '$output' statt '$4'." >&3; return 1; }
}

@test "TASK-97: chronicler/documenter effektiv deny auf Nicht-Governance-Pfade und shell/bash" {
  # Die fruehen "*"-allow-Eintraege (edit/write/apply_patch/shell/bash) werden
  # von spaeteren "*"-deny-Regeln ueberstimmt; effektiv bleibt deny.
  local agent action
  for agent in chronicler documenter; do
    for action in edit write apply_patch; do
      assert_effective "$agent" "$action" "src/main.rs" "deny"
    done
    for action in shell bash; do
      assert_effective "$agent" "$action" "rm -rf src" "deny"
      assert_effective "$agent" "$action" "echo hi" "deny"
    done
  done
}

@test "TASK-97: fast-generic effektiv deny fuer edit/write/apply_patch auf src/main.rs" {
  local action
  for action in edit write apply_patch; do
    assert_effective fast-generic "$action" "src/main.rs" "deny"
  done
}

@test "TASK-97: fast-generic bash/shell effektiv allow auf echo hi (Gegenprobe)" {
  # Gegenprobe nicht-vakuum: der Helper erkennt echte Allow-Regeln; die
  # letzten bash/shell-"*"-Eintraege der Baseline sind allow.
  assert_effective fast-generic bash "echo hi" "allow"
  assert_effective fast-generic shell "echo hi" "allow"
}

@test "TASK-97: chronicler/documenter edit/write effektiv allow auf docs/guide.md (Gegenprobe)" {
  # Gegenprobe nicht-vakuum: Governance-Pfade bleiben effektiv allow.
  local agent action
  for agent in chronicler documenter; do
    for action in edit write; do
      assert_effective "$agent" "$action" "docs/guide.md" "allow"
    done
  done
}
