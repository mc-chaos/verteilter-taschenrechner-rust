#!/usr/bin/env bats
# Linting: shellcheck tests/unit/warden_scope.bats
# Testing: bats tests/unit/warden_scope.bats
# Frameworks: bats, git, bash, python3
#
# TASK-102 Teil A (Abgleich _tpl_Project): Schreibhoheit der Rolle warden fuer
# die Pointer-Dateien und die PR-Vorlage. Geprueft wird auf drei Ebenen:
#   (1) Der echte commit-msg-Hook .githooks/hooks/commit-msg/060-role-write-scope
#       erlaubt warden die gestagten Dateien .github/PULL_REQUEST_TEMPLATE.md,
#       .github/copilot-instructions.md und .cursorrules (weiterhin auch
#       .github/workflows/ci.yml). Andere Rollen (governance, orchestrator)
#       werden fuer diese Pfade abgelehnt. Jeder Hook-Fall laeuft in einem
#       eigenen Wegwerf-Repository unter tmp/ (gitignoriert), die echte
#       Hook-Datei wird per bash ausgefuehrt; keine globalen Aenderungen.
#   (2) opencode.jsonc statisch (JSONC-Kommentare werden string-sicher
#       gestrippt, dann json.loads; keine opencode-Binary noetig):
#       effektive Last-Match-Wins-Werte (fnmatch) fuer warden edit/write/
#       apply_patch auf .cursorrules, worktrees/M13/x/.cursorrules,
#       .github/PULL_REQUEST_TEMPLATE.md und .github/copilot-instructions.md
#       sind allow; orchestrator edit/write auf .cursorrules ist deny; die
#       .github/**-Allows von warden bleiben exakt erhalten; die vier
#       _tpl_Project-Regeln stehen bei allen 8 Agenten unveraendert am Ende.
#   (3) Die Dateien .cursorrules und .github/copilot-instructions.md existieren
#       und verweisen auf AGENTS.md; .github/PULL_REQUEST_TEMPLATE.md existiert
#       und enthaelt eine Checkliste zu Abnahmekriterien, Tests und Gates.
# Alle Pruefungen sind nicht-vakuum: fehlende Datei, fehlender/leerer
# permissions-Block, falscher effect oder fehlender Hook-Pfad liefern rot.
# Die Permission-Helper werden per Kommando-Substitution statt per bats `run`
# aufgerufen, damit shellcheck SC2030/SC2031 nicht ausloest und die Datei ohne
# Disable-Direktive sauber ist.
#
# TASK-107 (skills-lock.json-Allow fuer warden): skills-lock.json gehoert zum
# warden-Scope (AGENTS.md-Rollentabelle, Hook 060-role-write-scope), aber die
# vier edit/write-Allows (Root + worktrees/**) fehlen in opencode.jsonc.
# Geprueft wird: (1) warden edit/write effektiv allow auf skills-lock.json und
# worktrees/M13/example/skills-lock.json; (2) die vier exakten Allow-Eintraege
# (action+resource) sind vorhanden; (3) Regression: orchestrator/smith bleiben
# effektiv deny fuer edit/write auf diese Pfade; (4) die vier Allows stehen im
# warden-Block vor den abschliessenden _tpl_Project-Regeln, und diese vier
# Schlussregeln bleiben exakt erhalten.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK="$ROOT/.githooks/hooks/commit-msg/060-role-write-scope"
  JSONC="$ROOT/opencode.jsonc"
  FIXTURE=""
}

teardown() {
  if [ -n "$FIXTURE" ]; then
    cd "$ROOT" || return 1
    rm -rf "$FIXTURE"
  fi
}

# new_fixture: legt ein Wegwerf-Repository unter tmp/ an und wechselt hinein.
# backlog/ aktiviert die Role-Trailer-Pflicht des Hooks.
new_fixture() {
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-warden-scope-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  git config user.name "Prover"
  git config user.email "prover@example.invalid"
  mkdir -p backlog
  git commit -q --allow-empty -m "init"
}

# stage_file <pfad>: legt eine Datei an und staged sie.
stage_file() {
  mkdir -p "$(dirname "$1")"
  printf 'x\n' > "$1"
  git add "$1"
}

# write_msg <trailer-zeile>: schreibt die Commit-Nachricht mit Role-Trailer.
write_msg() {
  {
    printf 'test: fixture\n\n'
    printf '%s\n' "$1"
  } > "$FIXTURE/msg"
}

# perm_query <mode> <agent> <action> <ziel>: liest agents.<agent>.permissions
# aus opencode.jsonc (JSONC string-sicher entstrippt).
#   mode=entry:     exakter action/resource-Treffer -> effect auf stdout;
#                   Exit 4 wenn kein Treffer, Exit 3 wenn permissions fehlt.
#   mode=effective: Last-Match-Wins via fnmatch -> Entscheidung auf stdout;
#                   Exit 3 wenn permissions fehlt. Default deny.
perm_query() {
  python3 - "$JSONC" "$1" "$2" "$3" "$4" <<'PY'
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
mode, agent, action, target = sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
perms = cfg.get("agents", {}).get(agent, {}).get("permissions")
if not isinstance(perms, list):
    sys.exit(3)
if mode == "entry":
    for e in perms:
        if isinstance(e, dict) and e.get("action") == action and e.get("resource") == target:
            print(e.get("effect"))
            sys.exit(0)
    sys.exit(4)
decision = "deny"
for e in perms:
    if not isinstance(e, dict):
        continue
    if fnmatch.fnmatchcase(action, str(e.get("action"))) \
       and fnmatch.fnmatchcase(target, str(e.get("resource"))):
        decision = e.get("effect")
print(decision)
sys.exit(0)
PY
}

# assert_effective <agent> <action> <path> <expected>: die effektive
# Last-Match-Entscheidung muss exakt expected sein.
assert_effective() {
  local got
  got="$(perm_query effective "$1" "$2" "$3")" \
    || { echo "FEHLER: agents.$1.permissions fehlt/nicht migriert." >&3; return 1; }
  [ "$got" = "$4" ] \
    || { echo "FEHLER: agents.$1 $2 $3 effektiv '$got' statt '$4'." >&3; return 1; }
}

# assert_entry <agent> <action> <resource> <expected>: ein exakter Eintrag
# (action+resource) muss vorhanden sein und genau diesen effect tragen.
assert_entry() {
  local got
  got="$(perm_query entry "$1" "$2" "$3")" \
    || { echo "FEHLER: Eintrag action='$2' resource='$3' fehlt in agents.$1.permissions." >&3; return 1; }
  [ "$got" = "$4" ] \
    || { echo "FEHLER: agents.$1 action='$2' resource='$3' ist '$got' statt '$4'." >&3; return 1; }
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

# --- Ebene 1: echter Rollen-Hook -------------------------------------------

@test "TASK-102: warden darf .github/PULL_REQUEST_TEMPLATE.md schreiben" {
  new_fixture
  stage_file .github/PULL_REQUEST_TEMPLATE.md
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'warden': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-102: warden darf .github/copilot-instructions.md schreiben" {
  new_fixture
  stage_file .github/copilot-instructions.md
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'warden': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-102: warden darf .cursorrules schreiben" {
  new_fixture
  stage_file .cursorrules
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'warden': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-102: warden darf die drei neuen Dateien zusammen schreiben" {
  new_fixture
  stage_file .github/PULL_REQUEST_TEMPLATE.md
  stage_file .github/copilot-instructions.md
  stage_file .cursorrules
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'warden': 3 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-102: warden darf weiterhin .github/workflows/ci.yml schreiben" {
  new_fixture
  stage_file .github/workflows/ci.yml
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'warden': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-102: warden darf src/main.rs nicht schreiben (kein Wildcard-Scope)" {
  new_fixture
  stage_file src/main.rs
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"src/main.rs"* ]]
}

@test "TASK-102: warden darf .cursorrules.bak nicht schreiben (exakte Datei, kein Praefix)" {
  new_fixture
  stage_file .cursorrules.bak
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".cursorrules.bak"* ]]
}

@test "TASK-102: governance darf .cursorrules nicht schreiben" {
  new_fixture
  stage_file .cursorrules
  write_msg "Role: governance"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".cursorrules"* ]]
}

@test "TASK-102: governance darf .github/PULL_REQUEST_TEMPLATE.md nicht schreiben" {
  new_fixture
  stage_file .github/PULL_REQUEST_TEMPLATE.md
  write_msg "Role: governance"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".github/PULL_REQUEST_TEMPLATE.md"* ]]
}

@test "TASK-102: governance darf .github/copilot-instructions.md nicht schreiben" {
  new_fixture
  stage_file .github/copilot-instructions.md
  write_msg "Role: governance"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".github/copilot-instructions.md"* ]]
}

@test "TASK-102: orchestrator darf .cursorrules nicht schreiben" {
  new_fixture
  stage_file .cursorrules
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".cursorrules"* ]]
}

@test "TASK-102: orchestrator darf .github/PULL_REQUEST_TEMPLATE.md nicht schreiben" {
  new_fixture
  stage_file .github/PULL_REQUEST_TEMPLATE.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *".github/PULL_REQUEST_TEMPLATE.md"* ]]
}

# --- Ebene 2: opencode.jsonc statisch --------------------------------------

@test "TASK-102: warden edit/write/apply_patch effektiv allow auf .cursorrules (Root und Worktree)" {
  local action path
  for action in edit write apply_patch; do
    for path in ".cursorrules" "worktrees/M13/x/.cursorrules"; do
      assert_effective warden "$action" "$path" allow
    done
  done
}

@test "TASK-102: warden edit/write/apply_patch effektiv allow auf die .github-Pointer/Template-Dateien" {
  local action path
  for action in edit write apply_patch; do
    for path in ".github/PULL_REQUEST_TEMPLATE.md" ".github/copilot-instructions.md"; do
      assert_effective warden "$action" "$path" allow
    done
  done
}

@test "TASK-102: orchestrator edit/write effektiv deny auf .cursorrules" {
  local action
  for action in edit write; do
    assert_effective orchestrator "$action" ".cursorrules" deny
  done
}

@test "TASK-102: warden .github/**-Allows bleiben exakt erhalten (edit/write/apply_patch)" {
  local action resource
  for action in edit write apply_patch; do
    for resource in ".github/**" "worktrees/**/.github/**"; do
      assert_entry warden "$action" "$resource" allow
    done
  done
}

@test "TASK-102: die vier _tpl_Project-Regeln stehen bei allen 8 Agenten unveraendert am Ende" {
  local out
  out="$(tpl_tail_check)" \
    || { echo "FEHLER: _tpl_Project-Regeln fehlen oder stehen nicht exakt am Ende: $out" >&3; return 1; }
}

# skills_lock_order_check: im warden-Block muessen die vier exakten
# skills-lock.json-Allows (edit/write x Root/Worktree) vorhanden sein, effect
# allow tragen und vor den letzten vier _tpl_Project-Regeln stehen; diese
# Schlussregeln muessen exakt erhalten bleiben. Exit 1 mit konkreter
# Abweichung; fehlende/leere permissions-Liste ist ebenfalls rot.
skills_lock_order_check() {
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
perms = cfg.get("agents", {}).get("warden", {}).get("permissions")
if not isinstance(perms, list) or not perms:
    print("warden: permissions fehlt/leer"); sys.exit(1)
tpl = "~/opencode/opencode-slim-test/_tpl_Project/*"
tail = [
    {"action": "external_directory", "resource": tpl, "effect": "allow"},
    {"action": "edit", "resource": tpl, "effect": "deny"},
    {"action": "write", "resource": tpl, "effect": "deny"},
    {"action": "apply_patch", "resource": tpl, "effect": "deny"},
]
if len(perms) < 4 or perms[-4:] != tail:
    print("warden: _tpl_Project-Regeln fehlen oder stehen nicht exakt am Ende")
    sys.exit(1)
problems = []
for action in ("edit", "write"):
    for resource in ("skills-lock.json", "worktrees/**/skills-lock.json"):
        idxs = [i for i, e in enumerate(perms)
                if isinstance(e, dict) and e.get("action") == action
                and e.get("resource") == resource]
        if not idxs:
            problems.append(f"Eintrag {action} {resource} fehlt"); continue
        for i in idxs:
            if perms[i].get("effect") != "allow":
                problems.append(f"Eintrag {action} {resource} ist nicht allow")
            if i >= len(perms) - 4:
                problems.append(f"Eintrag {action} {resource} steht nicht "
                                "vor den _tpl_Project-Regeln")
if problems:
    print("\n".join(problems)); sys.exit(1)
sys.exit(0)
PY
}

# --- Ebene 3: Datei-Pruefungen ---------------------------------------------

@test "TASK-102: .cursorrules existiert und verweist auf AGENTS.md" {
  local f="$ROOT/.cursorrules"
  [ -f "$f" ] || { echo "FEHLER: $f fehlt." >&3; return 1; }
  [ -s "$f" ] || { echo "FEHLER: $f ist leer." >&3; return 1; }
  grep -q "AGENTS.md" "$f" \
    || { echo "FEHLER: $f verweist nicht auf AGENTS.md." >&3; return 1; }
}

@test "TASK-102: .github/copilot-instructions.md existiert und verweist auf AGENTS.md" {
  local f="$ROOT/.github/copilot-instructions.md"
  [ -f "$f" ] || { echo "FEHLER: $f fehlt." >&3; return 1; }
  [ -s "$f" ] || { echo "FEHLER: $f ist leer." >&3; return 1; }
  grep -q "AGENTS.md" "$f" \
    || { echo "FEHLER: $f verweist nicht auf AGENTS.md." >&3; return 1; }
}

@test "TASK-102: .github/PULL_REQUEST_TEMPLATE.md enthaelt Checkliste zu Abnahmekriterien, Tests und Gates" {
  local f="$ROOT/.github/PULL_REQUEST_TEMPLATE.md"
  [ -f "$f" ] || { echo "FEHLER: $f fehlt." >&3; return 1; }
  [ -s "$f" ] || { echo "FEHLER: $f ist leer." >&3; return 1; }
  grep -Eq '^[[:space:]]*[-*] \[[ xX]\]' "$f" \
    || { echo "FEHLER: $f enthaelt keine Checklisten-Eintraege (- [ ])." >&3; return 1; }
  local term
  for term in Abnahmekriterien Tests Gates; do
    grep -qi "$term" "$f" \
      || { echo "FEHLER: Begriff '$term' fehlt in der Checkliste von $f." >&3; return 1; }
  done
}

# --- TASK-107: skills-lock.json-Allows fuer warden -------------------------

@test "TASK-107: warden edit effektiv allow auf skills-lock.json (Root und Worktree)" {
  local path
  for path in "skills-lock.json" "worktrees/M13/example/skills-lock.json"; do
    assert_effective warden edit "$path" allow
  done
}

@test "TASK-107: warden write effektiv allow auf skills-lock.json (Root und Worktree)" {
  local path
  for path in "skills-lock.json" "worktrees/M13/example/skills-lock.json"; do
    assert_effective warden write "$path" allow
  done
}

@test "TASK-107: warden hat die vier exakten skills-lock.json-Allow-Eintraege (edit/write, Root und Worktree)" {
  local action resource
  for action in edit write; do
    for resource in "skills-lock.json" "worktrees/**/skills-lock.json"; do
      assert_entry warden "$action" "$resource" allow
    done
  done
}

@test "TASK-107: orchestrator und smith bleiben effektiv deny fuer edit/write auf skills-lock.json" {
  local agent action path
  for agent in orchestrator smith; do
    for action in edit write; do
      for path in "skills-lock.json" "worktrees/M13/example/skills-lock.json"; do
        assert_effective "$agent" "$action" "$path" deny
      done
    done
  done
}

@test "TASK-107: die vier skills-lock.json-Allows stehen im warden-Block vor den _tpl_Project-Regeln" {
  local out
  out="$(skills_lock_order_check)" \
    || { echo "FEHLER: skills-lock.json-Allows fehlen, sind falsch oder stehen nicht vor den _tpl_Project-Regeln: $out" >&3; return 1; }
}