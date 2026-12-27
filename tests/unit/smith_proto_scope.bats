#!/usr/bin/env bats
# Linting: shellcheck tests/unit/smith_proto_scope.bats
# Testing: bats tests/unit/smith_proto_scope.bats
# Frameworks: bats, git, bash, python3
#
# TASK-96/TASK-97: Die Rolle smith darf proto/ schreiben (gRPC-Protobuf-Vertrag
# proto/calculator.proto laut SPECS Abschnitt 4 / ADR-0003). Geprueft wird
# das Verhalten an zwei Schnittstellen:
#   1. Der commit-msg-Hook .githooks/hooks/commit-msg/060-role-write-scope
#      akzeptiert gestagte Dateien unter proto/ fuer Role: smith (auch in
#      Unterverzeichnissen) und lehnt sie fuer andere Rollen weiterhin ab.
#      Die Freigabe gilt fuer das Verzeichnis proto/, nicht fuer Dateien
#      mit dem Praefix 'proto' (proto.md, protobuf/). Jeder Fall laeuft in
#      einem eigenen Fixture-Repository unter tmp/.
#   2. TASK-97: opencode.jsonc traegt die Permissions nativ als
#      agents.smith.permissions (Array aus {action, resource, effect}).
#      edit und write erlauben "proto/**" und "worktrees/**/proto/**";
#      "*" bleibt deny, die bestehenden Freigaben bleiben unveraendert.
#      apply_patch erlaubt kein proto/. Keine andere Rolle bekommt ein
#      allow-Muster fuer proto/. Die JSONC-Datei wird mit einem
#      Kommentar-Stripper gelesen, der Strings respektiert (keine
#      opencode-Binary; CI: nur python3/jq/bats).
# Die Gegenproben (andere Rollen, Praefix-Grenzen, Hook) sind Regressionsschutz
# und duerfen auch vor der Umsetzung gruen sein; RED liefern die positiven
# proto/-Faelle fuer die nativen Permission-Arrays.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK="$ROOT/.githooks/hooks/commit-msg/060-role-write-scope"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-smith-proto-XXXXXX")"
}

teardown() {
  rm -rf "$FIXTURE"
}

# make_fixture_repo: eigenes Git-Repository mit backlog/ (aktiviert die
# Trailer-Pflicht im Hook).
make_fixture_repo() {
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

# write_msg <trailer-zeile>: schreibt die Commit-Nachricht.
write_msg() {
  printf 'test: fixture\n\n%s\n' "$1" > "$FIXTURE/msg"
}

# native_effect <agent> <action> <resource>: effect des Eintrags aus
# agents.<agent>.permissions in opencode.jsonc. Exit 0 gefunden, 4 fehlt,
# 3 nicht migriert (agents/Agent/permissions fehlt oder kein Array).
native_effect() {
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
    if isinstance(entry, dict) and entry.get("action") == sys.argv[3] and entry.get("resource") == sys.argv[4]:
        print(entry.get("effect"))
        sys.exit(0)
sys.exit(4)
PY
}

# assert_native_pattern <agent> <action> <resource> <effect>.
assert_native_pattern() {
  run native_effect "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: Eintrag action='$2' resource='$3' fehlt in agents.$1.permissions (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: agents.$1.permissions action='$2' resource='$3' ist '$output' statt '$4'." >&3; return 1; }
}

# native_effective <agent> <action> <path>: effektive Last-Match-Entscheidung
# fuer einen konkreten Pfad. action- und resource-Muster werden mit fnmatch
# gematcht; der letzte Treffer in Array-Reihenfolge gewinnt, Default deny.
# Vorgelagerte "*"-allow-Eintraege (aus vorgelagerten Schichten) werden so von
# spaeteren "*"-deny-Regeln ueberstimmt (last match wins). Exit 3 nicht migriert.
native_effective() {
  python3 - "$ROOT/opencode.jsonc" "$1" "$2" "$3" <<'PY'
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

# assert_effective_not_allow <agent> <action> <path>: die effektive Entscheidung
# darf nicht allow sein (erwartet deny; ask wird als Hinweis gemeldet).
assert_effective_not_allow() {
  run native_effective "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: agents.$1.permissions nicht migriert (exit $status)." >&3; return 1; }
  if [ "$output" = "ask" ]; then
    echo "HINWEIS: agents.$1 $2 $3 ist 'ask' (keine Erlaubnis, aber unerwartet)." >&3
  fi
  [ "$output" != "allow" ] \
    || { echo "FEHLER: agents.$1 erlaubt $2 fuer $3 effektiv (allow)." >&3; return 1; }
}

# assert_effective_allow <agent> <action> <path>: Gegenprobe, dass der Helper
# echte Allow-Regeln erkennt (last match wins).
assert_effective_allow() {
  run native_effective "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: agents.$1.permissions nicht migriert (exit $status)." >&3; return 1; }
  [ "$output" = "allow" ] \
    || { echo "FEHLER: agents.$1 $2 $3 effektiv '$output' statt allow." >&3; return 1; }
}

@test "TASK-96: smith darf proto/calculator.proto schreiben" {
  make_fixture_repo
  stage_file proto/calculator.proto
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ] || { echo "Exit $status, Ausgabe: $output" >&3; return 1; }
  [[ "$output" == *"Rolle 'smith': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-96: smith darf proto/sub/calc.proto in Unterverzeichnissen schreiben" {
  make_fixture_repo
  stage_file proto/sub/calc.proto
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ] || { echo "Exit $status, Ausgabe: $output" >&3; return 1; }
  [[ "$output" == *"Rolle 'smith': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-96: orchestrator darf proto/calculator.proto nicht schreiben" {
  make_fixture_repo
  stage_file proto/calculator.proto
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"proto/calculator.proto"* ]]
}

@test "TASK-96: warden darf proto/calculator.proto nicht schreiben" {
  make_fixture_repo
  stage_file proto/calculator.proto
  write_msg "Role: warden"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"proto/calculator.proto"* ]]
}

@test "TASK-96: smith darf proto.md im Wurzelverzeichnis nicht schreiben" {
  # Gegenprobe: Die Freigabe gilt fuer das Verzeichnis proto/, nicht fuer
  # Dateien mit dem Praefix 'proto' (z. B. proto.md).
  make_fixture_repo
  stage_file proto.md
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"proto.md"* ]]
}

@test "TASK-96: smith darf protobuf/calc.proto nicht schreiben" {
  # Gegenprobe: protobuf/ ist ein anderes Verzeichnis als proto/.
  make_fixture_repo
  stage_file protobuf/calc.proto
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"protobuf/calc.proto"* ]]
}

@test "TASK-97: opencode.jsonc smith edit erlaubt proto/** und worktrees/**/proto/**; * bleibt deny" {
  assert_native_pattern smith edit "*" "deny"
  assert_native_pattern smith edit "proto/**" "allow"
  assert_native_pattern smith edit "worktrees/**/proto/**" "allow"
}

@test "TASK-97: opencode.jsonc smith write erlaubt proto/** und worktrees/**/proto/**; * bleibt deny" {
  assert_native_pattern smith write "*" "deny"
  assert_native_pattern smith write "proto/**" "allow"
  assert_native_pattern smith write "worktrees/**/proto/**" "allow"
}

@test "TASK-97: smith hat effektiv allow fuer proto-Pfade (Gegenprobe Last-Match)" {
  local action path
  for action in edit write; do
    for path in "proto/calculator.proto" "worktrees/foo/proto/calculator.proto"; do
      assert_effective_allow smith "$action" "$path"
    done
  done
}

@test "TASK-97: opencode.jsonc smith apply_patch erlaubt kein proto/" {
  local path
  for path in "proto/calculator.proto" "worktrees/foo/proto/calculator.proto"; do
    assert_effective_not_allow smith apply_patch "$path"
  done
}

@test "TASK-97: opencode.jsonc smith edit/write erlauben kein proto.md und kein protobuf/**" {
  local tool pattern
  for tool in edit write; do
    for pattern in "proto.md" "protobuf/**"; do
      run native_effect smith "$tool" "$pattern"
      # Eintrag fehlt (4) oder ist nicht allow; ein allow waere falsch.
      if [ "$status" -eq 0 ]; then
        [ "$output" != "allow" ] \
          || { echo "FEHLER: smith $tool erlaubt '$pattern'." >&3; return 1; }
      else
        [ "$status" -eq 4 ] \
          || { echo "FEHLER: agents.smith.permissions nicht migriert (exit $status)." >&3; return 1; }
      fi
    done
  done
}

@test "TASK-97: opencode.jsonc smith edit behaelt die bestehenden Freigaben unveraendert" {
  local pattern
  for pattern in \
    "src/**" "crates/**" \
    "services/backend/**" "services/frontend/**" "services/webui/**" \
    "Cargo.toml" "Cargo.lock" "package.json" "package-lock.json" \
    "pyproject.toml" "uv.lock" "tsconfig.json" "tsconfig.*.json" \
    "eslint.config.js" ".prettierrc.json" \
    "worktrees/**/src/**" "worktrees/**/crates/**" \
    "worktrees/**/services/backend/**" "worktrees/**/services/frontend/**" \
    "worktrees/**/services/webui/**" \
    "worktrees/**/Cargo.toml" "worktrees/**/Cargo.lock" \
    "worktrees/**/package.json" "worktrees/**/package-lock.json" \
    "worktrees/**/pyproject.toml" "worktrees/**/uv.lock" \
    "worktrees/**/tsconfig.json" "worktrees/**/tsconfig.*.json" \
    "worktrees/**/eslint.config.js" "worktrees/**/.prettierrc.json"; do
    assert_native_pattern smith edit "$pattern" "allow"
  done
}

@test "TASK-97: opencode.jsonc smith write behaelt die bestehenden Freigaben unveraendert" {
  local pattern
  for pattern in \
    "src/**" "crates/**" \
    "services/backend/**" "services/frontend/**" "services/webui/**" \
    "Cargo.toml" "Cargo.lock" "package.json" "package-lock.json" \
    "pyproject.toml" "uv.lock" "tsconfig.json" "tsconfig.*.json" \
    "eslint.config.js" ".prettierrc.json" \
    "worktrees/**/src/**" "worktrees/**/crates/**" \
    "worktrees/**/services/backend/**" "worktrees/**/services/frontend/**" \
    "worktrees/**/services/webui/**" \
    "worktrees/**/Cargo.toml" "worktrees/**/Cargo.lock" \
    "worktrees/**/package.json" "worktrees/**/package-lock.json" \
    "worktrees/**/pyproject.toml" "worktrees/**/uv.lock" \
    "worktrees/**/tsconfig.json" "worktrees/**/tsconfig.*.json" \
    "worktrees/**/eslint.config.js" "worktrees/**/.prettierrc.json"; do
    assert_native_pattern smith write "$pattern" "allow"
  done
}

@test "TASK-97: opencode.jsonc erlaubt kein proto/ fuer andere Rollen" {
  # Last-Match-Auswertung fuer realistische proto-Pfade: vorgelagerte
  # "*"-allow-Eintraege (chronicler/documenter) werden von spaeteren
  # "*"-deny-Regeln ueberstimmt; effektiv bleibt proto/ deny.
  local agent action path
  for agent in orchestrator prover warden judge chronicler documenter fast-generic; do
    for action in edit write apply_patch; do
      for path in "proto/calculator.proto" "worktrees/foo/proto/calculator.proto"; do
        assert_effective_not_allow "$agent" "$action" "$path"
      done
    done
  done
}
