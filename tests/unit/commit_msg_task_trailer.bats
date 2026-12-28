#!/usr/bin/env bats
# Linting: shellcheck tests/unit/commit_msg_task_trailer.bats
# Testing: bats tests/unit/commit_msg_task_trailer.bats
# Frameworks: bats, bash, git
#
# TASK-102 Teil B: Der commit-msg-Hook 010-conventional-commits erzwingt ab
# Projektstart (backlog/ im cwd vorhanden) den `Task:`-Trailer. Ausnahme ist
# der taegliche Backlog-Branch (Role: backlog). Geprueft wird der Hook direkt
# mit Nachrichtendateien in einem Fixture-Verzeichnis unter tmp/:
#   (1) gueltiger Conventional-Betreff + Role: warden + Task: TASK-102
#       -> Exit 0.
#   (2) gueltiger Betreff + Role: warden, aber ohne Task-Trailer -> Exit != 0
#       mit deutscher Meldung "'Task:'-Trailer fehlt." (RED: der alte Hook
#       kennt die Task-Pflicht nicht).
#   (3) Role: backlog ohne Task-Trailer -> Exit 0 (Backlog-Ausnahme).
#   (4) Gegenprobe: Task-Trailer vorhanden, aber Betreff nicht konventionell
#       -> Exit != 0; ohne Stub greift die eingebaute Regex-Pruefung.
# Determinismus: PATH zeigt auf ein Fixture-bin mit Symlinks auf die
# benoetigten Werkzeuge und optional einen Stub conventional-pre-commit
# (Exit 0). uvx und das echte conventional-pre-commit sind ausgeschlossen;
# es wird nichts aus dem Netz geladen.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK="$ROOT/.githooks/hooks/commit-msg/010-conventional-commits"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-commit-msg-XXXXXX")"
  cd "$FIXTURE" || return 1
  # Projektstart-Bedingung des Hooks: backlog/ vorhanden.
  mkdir -p backlog bin
  local tool
  for tool in sed tail tr grep cat sort head awk; do
    ln -s "$(command -v "$tool")" "$FIXTURE/bin/$tool"
  done
  MSG="$FIXTURE/msg.txt"
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

# install_cpc_stub: conventional-pre-commit als Stub, der immer Exit 0
# liefert, damit die Conventional-Stufe deterministisch nicht blockiert.
install_cpc_stub() {
  printf '#!/bin/sh\nexit 0\n' > "$FIXTURE/bin/conventional-pre-commit"
  chmod +x "$FIXTURE/bin/conventional-pre-commit"
}

# run_hook: Hook mit minimalem PATH und der Nachrichtendatei aufrufen.
run_hook() {
  run env PATH="$FIXTURE/bin" "$HOOK" "$MSG"
}

@test "TASK-102: (1) gueltiger Betreff mit Role- und Task-Trailer wird angenommen" {
  install_cpc_stub
  printf 'feat(hooks): Task-Trailer erzwingen\n\nRole: warden\nTask: TASK-102\n' > "$MSG"
  run_hook
  [ "$status" -eq 0 ] || { echo "FEHLER: gueltige Nachricht abgelehnt: $output" >&3; return 1; }
}

@test "TASK-102: (2) fehlender Task-Trailer wird mit deutscher Meldung abgelehnt" {
  install_cpc_stub
  printf 'feat(hooks): Task-Trailer erzwingen\n\nRole: warden\n' > "$MSG"
  run_hook
  [ "$status" -ne 0 ] || { echo "FEHLER: Nachricht ohne Task-Trailer wurde angenommen: $output" >&3; return 1; }
  [[ "$output" == *"'Task:'-Trailer fehlt."* ]] \
    || { echo "FEHLER: erwartete Meldung \"'Task:'-Trailer fehlt.\" nicht in: $output" >&3; return 1; }
}

@test "TASK-102: (3) Role: backlog ist auch ohne Task-Trailer erlaubt" {
  install_cpc_stub
  printf 'chore(backlog): Tagesstand\n\nRole: backlog\n' > "$MSG"
  run_hook
  [ "$status" -eq 0 ] || { echo "FEHLER: Backlog-Ausnahme greift nicht: $output" >&3; return 1; }
}

@test "TASK-102: (4) nicht konventioneller Betreff scheitert trotz Task-Trailer" {
  # Kein Stub: die eingebaute Regex-Pruefung (Stufe 3) muss greifen.
  printf 'kein conventional betreff\n\nRole: warden\nTask: TASK-102\n' > "$MSG"
  run_hook
  [ "$status" -ne 0 ] || { echo "FEHLER: nicht konventioneller Betreff wurde angenommen: $output" >&3; return 1; }
  [[ "$output" == *"Conventional Commits"* ]] \
    || { echo "FEHLER: Meldung nennt Conventional Commits nicht: $output" >&3; return 1; }
}