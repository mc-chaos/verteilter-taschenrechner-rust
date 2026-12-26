#!/usr/bin/env bats
# Linting: shellcheck tests/unit/role_write_scope.bats
# Testing: bats tests/unit/role_write_scope.bats
# Frameworks: bats, git, bash
#
# F-40: Regressionstests fuer den commit-msg-Hook
# .githooks/hooks/commit-msg/060-role-write-scope.
# Geprueft werden eine Rolle innerhalb ihrer Schreibhoheit, eine Rolle
# ausserhalb ihrer Schreibhoheit und ein fehlender Role-Trailer.
# Jeder Fall laeuft in einem eigenen Fixture-Repository unter tmp/.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK="$ROOT/.githooks/hooks/commit-msg/060-role-write-scope"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-role-scope-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  git config user.name "Prover"
  git config user.email "prover@example.invalid"
  # backlog/ aktiviert die Trailer-Pflicht.
  mkdir -p backlog
  git commit -q --allow-empty -m "init"
}

teardown() {
  cd "$ROOT" || return 1
  rm -rf "$FIXTURE"
}

# stage_file <pfad>: legt eine Datei an und staged sie.
stage_file() {
  mkdir -p "$(dirname "$1")"
  printf 'x\n' > "$1"
  git add "$1"
}

# write_msg <trailer-zeile oder leer>: schreibt die Commit-Nachricht.
write_msg() {
  {
    printf 'test: fixture\n\n'
    [ -z "${1:-}" ] || printf '%s\n' "$1"
  } > "$FIXTURE/msg"
}

@test "F-40: Rolle innerhalb der Schreibhoheit wird erlaubt" {
  stage_file tests/unit/a.bats
  write_msg "Role: prover"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'prover': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "F-40: Rolle ausserhalb der Schreibhoheit wird abgelehnt" {
  stage_file src/main.rs
  write_msg "Role: prover"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"src/main.rs"* ]]
}

@test "F-40: fehlender Role-Trailer wird abgelehnt" {
  stage_file tests/unit/a.bats
  write_msg ""
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"keinen 'Role:'-Trailer"* ]]
}

@test "F-40: orchestrator darf AGENTS.md schreiben" {
  stage_file AGENTS.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
}

@test "F-40: orchestrator darf .slim/codemap.json schreiben" {
  stage_file .slim/codemap.json
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
}

@test "F-40: orchestrator darf codemap.md im Wurzelverzeichnis schreiben" {
  stage_file codemap.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
}

@test "F-40: orchestrator darf */codemap.md in erster Ebene schreiben" {
  stage_file src/codemap.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
}

@test "F-40: orchestrator darf src/a/codemap.md in beliebiger Tiefe schreiben" {
  stage_file src/a/codemap.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'orchestrator': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "F-40: orchestrator darf services/webui/codemap.md schreiben" {
  stage_file services/webui/codemap.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'orchestrator': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "F-40: orchestrator darf codemap.md.bak nicht schreiben" {
  stage_file codemap.md.bak
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"codemap.md.bak"* ]]
}

@test "F-40: smith darf docs/codemap.md nicht schreiben" {
  stage_file docs/codemap.md
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"docs/codemap.md"* ]]
}

@test "F-40: orchestrator darf src/main.rs nicht schreiben" {
  stage_file src/main.rs
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"src/main.rs"* ]]
}

@test "TASK-95: orchestrator darf backlog/tasks/task-95 - orchestrator-backlog.md schreiben" {
  stage_file "backlog/tasks/task-95 - orchestrator-backlog.md"
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'orchestrator': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-95: orchestrator darf backlog/config.yml schreiben" {
  stage_file backlog/config.yml
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Rolle 'orchestrator': 1 Datei(en) innerhalb der Schreibhoheit."* ]]
}

@test "TASK-95: orchestrator darf backlog.md im Wurzelverzeichnis nicht schreiben" {
  # Gegenprobe: Die Freigabe gilt fuer das Verzeichnis backlog/, nicht fuer
  # Dateien mit dem Praefix 'backlog' (z. B. backlog.md oder backlogx/).
  stage_file backlog.md
  write_msg "Role: orchestrator"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"backlog.md"* ]]
}

@test "F-40: governance darf SECURITY.md im Wurzelverzeichnis schreiben" {
  stage_file SECURITY.md
  write_msg "Role: governance"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 0 ]
}

@test "F-40: smith darf SECURITY.md nicht schreiben" {
  stage_file SECURITY.md
  write_msg "Role: smith"
  run bash "$HOOK" "$FIXTURE/msg"
  [ "$status" -eq 1 ]
  [[ "$output" == *"darf diese Pfade nicht schreiben"* ]]
  [[ "$output" == *"SECURITY.md"* ]]
}
