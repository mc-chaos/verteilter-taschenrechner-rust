#!/usr/bin/env bats
# Linting: shellcheck tests/unit/smith_proto_scope.bats
# Testing: bats tests/unit/smith_proto_scope.bats
# Frameworks: bats, git, bash, python3
#
# TASK-96: Die Rolle smith darf proto/ schreiben (gRPC-Protobuf-Vertrag
# proto/calculator.proto laut SPECS Abschnitt 4 / ADR-0003). Geprueft wird
# das Verhalten an zwei Schnittstellen:
#   1. Der commit-msg-Hook .githooks/hooks/commit-msg/060-role-write-scope
#      akzeptiert gestagte Dateien unter proto/ fuer Role: smith (auch in
#      Unterverzeichnissen) und lehnt sie fuer andere Rollen weiterhin ab.
#      Die Freigabe gilt fuer das Verzeichnis proto/, nicht fuer Dateien
#      mit dem Praefix 'proto' (proto.md, protobuf/). Jeder Fall laeuft in
#      einem eigenen Fixture-Repository unter tmp/.
#   2. Die Plugin-Config .opencode/oh-my-opencode-slim.json erlaubt unter
#      agents.smith.permission.edit und .write die Muster "proto/**" und
#      "worktrees/**/proto/**" (allow); "*" bleibt deny, die bestehenden
#      Freigaben bleiben unveraendert erhalten. Keine andere Rolle bekommt
#      ein allow-Muster fuer proto/. Die Datei ist reines JSON und wird
#      mit python3/json gelesen.
# Die Gegenproben (andere Rollen, Praefix-Grenzen, bestehende Pfade) sind
# Regressionsschutz und duerfen auch vor der Umsetzung gruen sein; RED
# liefern die positiven proto/-Faelle fuer Hook und Plugin-Config.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK="$ROOT/.githooks/hooks/commit-msg/060-role-write-scope"
  CONFIG="$ROOT/.opencode/oh-my-opencode-slim.json"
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

# plugin_value <agent> <block> <muster>: gibt den Wert eines Musters aus
# agents.<agent>.permission.<block> der Plugin-Config aus. Reines JSON,
# daher python3/json statt Textmustern. Exit 4: Muster fehlt; Exit 3: Block
# ist keine Muster-Map; fehlende Datei/JSON-Fehler scheitern laut.
plugin_value() {
  python3 - "$CONFIG" "$1" "$2" "$3" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as fh:
    cfg = json.load(fh)
block = cfg["agents"][sys.argv[2]]["permission"][sys.argv[3]]
if not isinstance(block, dict):
    sys.exit(3)
if sys.argv[4] not in block:
    sys.exit(4)
print(block[sys.argv[4]])
PY
}

# assert_plugin_pattern <agent> <block> <muster> <wert>: Muster muss mit
# diesem Wert in der Plugin-Config stehen.
assert_plugin_pattern() {
  run plugin_value "$1" "$2" "$3"
  [ "$status" -eq 0 ] \
    || { echo "FEHLER: Muster '$3' fehlt in agents.$1.permission.$2 der Plugin-Config (exit $status)." >&3; return 1; }
  [ "$output" = "$4" ] \
    || { echo "FEHLER: '$3' in agents.$1.permission.$2 ist '$output' statt '$4'." >&3; return 1; }
}

# plugin_proto_locked <agent>: edit/write duerfen proto/ nicht erlauben.
# "*" muss deny bleiben (sonst erlaubt der Default auch proto/), und kein
# allow-Muster darf proto/ abdecken ("proto" im Muster oder ein pauschales
# "**"). Ein skalares "deny" ist ebenfalls gesperrt; ein anderer Skalar
# (z. B. "allow") waere eine offene Flanke.
plugin_proto_locked() {
  python3 - "$CONFIG" "$1" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as fh:
    cfg = json.load(fh)
perms = cfg["agents"][sys.argv[2]]["permission"]
for tool in ("edit", "write"):
    block = perms.get(tool)
    if block is None:
        continue
    if isinstance(block, str):
        if block != "deny":
            print(f"{tool}: skalarer Wert '{block}' statt deny")
            sys.exit(1)
        continue
    if block.get("*") != "deny":
        print(f"{tool}: Wildcard '*' ist nicht deny")
        sys.exit(1)
    bad = [k for k, v in block.items()
           if v == "allow" and ("proto" in k or k == "**")]
    if bad:
        print(f"{tool}: " + ", ".join(bad))
        sys.exit(1)
PY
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

@test "TASK-96: Plugin-Config smith edit erlaubt proto/** und worktrees/**/proto/**; * bleibt deny" {
  assert_plugin_pattern smith edit "*" "deny"
  assert_plugin_pattern smith edit "proto/**" "allow"
  assert_plugin_pattern smith edit "worktrees/**/proto/**" "allow"
}

@test "TASK-96: Plugin-Config smith write erlaubt proto/** und worktrees/**/proto/**; * bleibt deny" {
  assert_plugin_pattern smith write "*" "deny"
  assert_plugin_pattern smith write "proto/**" "allow"
  assert_plugin_pattern smith write "worktrees/**/proto/**" "allow"
}

@test "TASK-96: Plugin-Config smith edit behaelt die bestehenden Freigaben unveraendert" {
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
    assert_plugin_pattern smith edit "$pattern" "allow"
  done
}

@test "TASK-96: Plugin-Config smith write behaelt die bestehenden Freigaben unveraendert" {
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
    assert_plugin_pattern smith write "$pattern" "allow"
  done
}

@test "TASK-96: Plugin-Config erlaubt kein proto/ fuer andere Rollen" {
  local agent
  for agent in orchestrator prover warden judge chronicler documenter fast-generic; do
    run plugin_proto_locked "$agent"
    [ "$status" -eq 0 ] \
      || { echo "FEHLER: $agent erlaubt proto/ in der Plugin-Config: $output" >&3; return 1; }
  done
}