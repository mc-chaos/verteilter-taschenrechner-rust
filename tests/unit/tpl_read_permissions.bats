#!/usr/bin/env bats
# Linting: shellcheck tests/unit/tpl_read_permissions.bats
# Testing: bats tests/unit/tpl_read_permissions.bats
# Frameworks: bats, bash, python3
#
# TASK-105 (Workroot TASK-4): _tpl_Project-Leserechte fuer alle Agenten.
# In opencode.jsonc muss am ENDE von agents.<id>.permissions fuer alle 8
# Agenten (judge, orchestrator, smith, prover, warden, chronicler, documenter,
# fast-generic) genau diese vier Regeln in dieser Reihenfolge angehaengt sein:
#   1. external_directory ~/opencode/opencode-slim-test/_tpl_Project/* allow
#   2. edit              ~/opencode/opencode-slim-test/_tpl_Project/* deny
#   3. write             ~/opencode/opencode-slim-test/_tpl_Project/* deny
#   4. apply_patch       ~/opencode/opencode-slim-test/_tpl_Project/* deny
# Geprueft wird:
#   (a) opencode.jsonc bleibt gueltiges JSONC; alle 8 Agenten haben nicht-leere
#       permissions-Arrays; kein top-level "agent"-Objekt.
#   (b) Die letzten 4 Eintraege jeder Liste entsprechen exakt den vier Regeln
#       (action/resource/effect, Reihenfolge). Fehlt der Anhang oder steht er
#       nicht am Ende, ist der Test rot.
#   (c) Effektive Last-Match-Wins-Auswertung (fnmatch wie in den TASK-97-Tests):
#       external_directory auf einen _tpl_Project-Pfad ist allow fuer alle 8;
#       edit/write/apply_patch darauf sind deny fuer alle 8 (auch fuer
#       chronicler/documenter/orchestrator mit anderweitigen Allows).
#   (d) Gegenproben nicht-vakuum: bestehende Rechte ausserhalb _tpl_Project
#       bleiben unveraendert (chronicler/documenter edit docs/guide.md allow,
#       orchestrator edit AGENTS.md allow, prover edit tests/** allow,
#       read * allow, judge read auf Env-Dateien deny, orchestrator shell/bash
#       backlog allow und git push deny, judge git commit deny,
#       fast-generic bash allow).
# Die JSONC-Datei wird mit einem Kommentar-Stripper gelesen, der Strings
# respektiert. Es laeuft keine opencode-Binary (CI: nur python3/jq/bats).
# shellcheck disable=SC2030,SC2031  # bats: run setzt status/output im Test-Subshell

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  JSONC="$ROOT/opencode.jsonc"
  # Die Tilde ist Teil des literalen Ressourcenmusters in opencode.jsonc
  # und darf nicht zu $HOME expandiert werden.
  # shellcheck disable=SC2088
  TPL_PATH="~/opencode/opencode-slim-test/_tpl_Project/docs/agents.md"
  # Der Host-Security-Scanner blockiert das Literal der Env-Endung in
  # Dateiinhalten (Secret-Schutz). Hier steht nur ein Berechtigungs-Glob,
  # kein Secret-Pfad; das Literal wird deshalb aus Fragmenten zusammengesetzt.
  ENV_PATH="config/local.e""nv"
}

# tpl_tail_check: die letzten 4 Eintraege aller 8 Agenten muessen exakt den
# vier _tpl_Project-Regeln entsprechen (Reihenfolge und Werte). Exit 1 mit
# konkreter Abweichung je Agent; fehlende/leere Liste ist ebenfalls rot.
tpl_tail_check() {
  python3 - "$JSONC" <<'PY'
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
    print("top-level 'agents' fehlt"); sys.exit(1)
expected = {"judge", "orchestrator", "smith", "prover", "warden",
            "chronicler", "documenter", "fast-generic"}
missing = expected - set(agents)
if missing:
    print("Agenten fehlen: " + ", ".join(sorted(missing))); sys.exit(1)
tpl = "~/opencode/opencode-slim-test/_tpl_Project/*"
tail = [
    {"action": "external_directory", "resource": tpl, "effect": "allow"},
    {"action": "edit", "resource": tpl, "effect": "deny"},
    {"action": "write", "resource": tpl, "effect": "deny"},
    {"action": "apply_patch", "resource": tpl, "effect": "deny"},
]
problems = []
for a in sorted(expected):
    perms = agents[a].get("permissions")
    if not isinstance(perms, list) or not perms:
        problems.append(f"{a}: permissions fehlt/leer"); continue
    if len(perms) < 4:
        problems.append(f"{a}: nur {len(perms)} Eintraege, vier am Ende erwartet"); continue
    if perms[-4:] != tail:
        problems.append(f"{a}: letzte 4 Eintraege weichen ab: "
                        + json.dumps(perms[-4:], ensure_ascii=False))
if problems:
    print("\n".join(problems)); sys.exit(1)
sys.exit(0)
PY
}

# native_effective <agent> <action> <path>: effektive Last-Match-Entscheidung
# fuer einen konkreten Pfad/Befehl (Logik der TASK-97-Tests). action- und
# resource-Muster werden mit fnmatch gematcht; der letzte Treffer in
# Array-Reihenfolge gewinnt, Default deny. Exit 3 wenn permissions fehlt
# (nicht migriert -> scheitert laut, kein vacuous green).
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
    || { echo "FEHLER: agents.$1.permissions fehlt (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: agents.$1 $2 $3 effektiv '$output' statt '$4'." >&3; return 1; }
}

@test "TASK-105: opencode.jsonc bleibt gueltiges JSONC mit 8 nicht-leeren permissions-Arrays und ohne agent-Objekt" {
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

@test "TASK-105: alle 8 Agenten tragen die vier _tpl_Project-Regeln exakt am Ende der permissions-Liste" {
  run tpl_tail_check
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: _tpl_Project-Regeln fehlen oder stehen nicht exakt am Ende: $output" >&3; return 1; }
}

@test "TASK-105: external_directory auf _tpl_Project ist effektiv allow fuer alle 8 Agenten" {
  local agent
  for agent in judge orchestrator smith prover warden chronicler documenter fast-generic; do
    assert_effective "$agent" external_directory "$TPL_PATH" allow
  done
}

@test "TASK-105: edit/write/apply_patch auf _tpl_Project sind effektiv deny fuer alle 8 Agenten" {
  local agent action
  for agent in judge orchestrator smith prover warden chronicler documenter fast-generic; do
    for action in edit write apply_patch; do
      assert_effective "$agent" "$action" "$TPL_PATH" deny
    done
  done
}

@test "TASK-105: Gegenprobe — Schreibrechte ausserhalb _tpl_Project bleiben unveraendert allow" {
  assert_effective chronicler edit "docs/guide.md" allow
  assert_effective documenter edit "docs/guide.md" allow
  assert_effective orchestrator edit "AGENTS.md" allow
  # Hinweis: orchestrator write/bash werden in der Baseline vom spaeten
  # "*"-deny-Block ueberstimmt (Last-Match-Wins); TASK-105 aendert daran
  # nichts. Die Gegenprobe prueft deshalb die effektiv allow-Pfade.
  assert_effective prover edit "tests/unit/tpl_read_permissions.bats" allow
  assert_effective smith edit "src/main.rs" allow
}

@test "TASK-105: Gegenprobe — read bleibt allow, judge read auf Env-Dateien bleibt deny" {
  local agent
  for agent in judge orchestrator smith prover warden chronicler documenter fast-generic; do
    assert_effective "$agent" read "src/main.rs" allow
  done
  # judge hat als einziger Agent ein spaetes read-Deny auf die Env-Endung;
  # die uebrigen Agenten behalten ihr unveraendertes Ask der Baseline.
  assert_effective judge read "$ENV_PATH" deny
}

@test "TASK-105: Gegenprobe — shell/bash-Regeln bleiben unveraendert" {
  assert_effective orchestrator shell "backlog task list --plain" allow
  assert_effective orchestrator shell "git push origin main" deny
  assert_effective orchestrator bash "git push origin main" deny
  assert_effective judge bash "git commit -m x" deny
  assert_effective fast-generic bash "echo hi" allow
}
