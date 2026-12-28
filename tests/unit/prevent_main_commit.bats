#!/usr/bin/env bats
# Linting: shellcheck tests/unit/prevent_main_commit.bats
# Testing: bats tests/unit/prevent_main_commit.bats
# Frameworks: bats, git, bash
#
# TASK-100 (E2-2026-12-28-SYNC-REGEL): Der pre-commit-Hook unter
# .githooks/hooks/pre-commit/ lehnt direkte Commits auf main ab, erlaubt
# Merge-Commits (MERGE_HEAD vorhanden) und Commits auf anderen Branches.
# Geprueft wird das Verhalten ueber echtes `git commit` in einem Wegwerf-
# Repository unter tmp/, nicht statisch:
#   (a) main: direkter Commit abgelehnt (Exit != 0, kein Commit, deutsche
#       Hook-Meldung mit Hinweis auf main/Merge).
#   (b) main: Merge-Commit mit MERGE_HEAD erlaubt (Exit 0, Merge-Commit mit
#       zwei Eltern existiert). Erzeugt via `git merge --no-commit --no-ff`
#       + `git commit`, damit der pre-commit-Hook mit MERGE_HEAD laeuft.
#   (c) Feature-Branch: direkter Commit erlaubt.
#   (d) Nicht-vakuum: schlaegt fehl, wenn .githooks/hooks/pre-commit/ keinen
#       ausfuehrbaren Hook enthaelt; (a) prueft zusaetzlich, dass kein Commit
#       entsteht (HEAD unveraendert).
# Hook-Einbindung wie in CI/autohook: core.hooksPath zeigt auf einen
# Fixture-Wrapper, der die versionierten pre-commit-Skripte des Projekts in
# Reihenfolge ausfuehrt (Abbruch beim ersten Fehler, wie autohook.sh run_hook).
# Jeder Fall laeuft in einem eigenen Fixture-Repository unter tmp/.
#
# TASK-102 Teil B: Der Guard heisst kuenftig 090-main-commit-guard; die alte
# Datei 010-prevent-main-commit entfaellt. Zusaetzliche Verhaltensfaelle:
#   (e) detached HEAD: Commit wird zugelassen.
#   (f) verknuepfter Worktree auf main: direkter Commit wird abgelehnt
#       (Exit != 0, kein Commit).
#   (g) verknuepfter Worktree auf main: Merge-Commit mit MERGE_HEAD wird
#       zugelassen; MERGE_HEAD liegt im worktree-eigenen Git-Dir.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  PROJECT_PRE_COMMIT="$ROOT/.githooks/hooks/pre-commit"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-main-commit-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  git symbolic-ref HEAD refs/heads/main
  git config user.name "Prover"
  git config user.email "prover@example.invalid"
  # Seed-Commit OHNE Hooks, damit main eine Basis hat; danach Hooks scharf.
  git commit -q --allow-empty -m "init"
  install_fixture_hooks
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

# install_fixture_hooks: core.hooksPath auf einen Wrapper legen, der die
# echten pre-commit-Skripte des Projekts ausfuehrt (wie autohook.sh run_hook).
install_fixture_hooks() {
  mkdir -p "$FIXTURE/hooks"
  cat > "$FIXTURE/hooks/pre-commit" <<WRAPPER
#!/usr/bin/env bash
set -euo pipefail
HOOK_DIR="$PROJECT_PRE_COMMIT"
[ -d "\$HOOK_DIR" ] || exit 0
for h in "\$HOOK_DIR"/*; do
  [ -f "\$h" ] || continue
  [ -x "\$h" ] || continue
  "\$h" "\$@"
done
WRAPPER
  chmod +x "$FIXTURE/hooks/pre-commit"
  git config core.hooksPath "$FIXTURE/hooks"
}

# stage_file <pfad>: legt eine Datei an und staged sie.
stage_file() {
  mkdir -p "$(dirname "$1")"
  printf 'x\n' > "$1"
  git add "$1"
}

@test "TASK-100: (d) Projekt-pre-commit-Verzeichnis enthaelt einen ausfuehrbaren Hook" {
  [ -d "$PROJECT_PRE_COMMIT" ] || { echo "FEHLER: $PROJECT_PRE_COMMIT fehlt." >&3; return 1; }
  local count=0 h
  for h in "$PROJECT_PRE_COMMIT"/*; do
    [ -f "$h" ] && [ -x "$h" ] && count=$((count + 1))
  done
  [ "$count" -ge 1 ] || { echo "FEHLER: kein ausfuehrbarer Hook in $PROJECT_PRE_COMMIT." >&3; return 1; }
  # Der Fixture-Wrapper muss aktiv sein, sonst waeren (a)-(c) vakuum.
  [ "$(git config --get core.hooksPath)" = "$FIXTURE/hooks" ] \
    || { echo "FEHLER: core.hooksPath zeigt nicht auf den Fixture-Wrapper." >&3; return 1; }
  [ -x "$FIXTURE/hooks/pre-commit" ] || { echo "FEHLER: Fixture-Wrapper nicht ausfuehrbar." >&3; return 1; }
}

@test "TASK-100: (a) direkter Commit auf main wird abgelehnt und erzeugt keinen Commit" {
  local head_before
  head_before="$(git rev-parse HEAD)"
  stage_file direkt.txt
  run git commit -m "direkt auf main"
  [ "$status" -ne 0 ] || { echo "FEHLER: Commit auf main wurde erlaubt (Exit 0): $output" >&3; return 1; }
  # Kein Commit entstanden: HEAD unveraendert.
  [ "$(git rev-parse HEAD)" = "$head_before" ] \
    || { echo "FEHLER: HEAD hat sich trotz Ablehnung geaendert." >&3; return 1; }
  # Deutsche Hook-Meldung mit Hinweis auf main / Merge-Regel.
  [[ "$output" == *main* ]] || { echo "FEHLER: Meldung erwaehnt main nicht: $output" >&3; return 1; }
  [[ "$output" == *"FEHLER"* || "$output" == *"nicht"* || "$output" == *"Merge"* || "$output" == *"abgelehnt"* ]] \
    || { echo "FEHLER: keine deutsche Hinweis-Meldung: $output" >&3; return 1; }
  # Datei bleibt gestagt (Commit wurde nicht erzeugt).
  git diff --cached --name-only | grep -qx direkt.txt \
    || { echo "FEHLER: direkt.txt nicht mehr gestagt (Commit doch erzeugt?)." >&3; return 1; }
}

@test "TASK-100: (b) Merge-Commit auf main mit MERGE_HEAD wird erlaubt" {
  git checkout -q -b feature-merge
  stage_file merge.txt
  run git commit -m "auf feature"
  [ "$status" -eq 0 ] || { echo "FEHLER: Feature-Commit scheiterte: $output" >&3; return 1; }
  git checkout -q main
  git merge -q --no-commit --no-ff feature-merge
  # MERGE_HEAD muss vorhanden sein, damit der Hook den Merge erkennt.
  git rev-parse -q --verify MERGE_HEAD >/dev/null \
    || { echo "FEHLER: MERGE_HEAD fehlt vor dem Merge-Commit." >&3; return 1; }
  run git commit -m "Merge feature-merge nach main"
  [ "$status" -eq 0 ] || { echo "FEHLER: Merge-Commit auf main abgelehnt: $output" >&3; return 1; }
  # Merge-Commit existiert und hat zwei Eltern.
  [ "$(git rev-list --parents -n 1 HEAD | wc -w)" -eq 3 ] \
    || { echo "FEHLER: HEAD ist kein Merge-Commit mit zwei Eltern." >&3; return 1; }
}

@test "TASK-100: (c) direkter Commit auf Feature-Branch foo wird erlaubt" {
  git checkout -q -b foo
  stage_file foo.txt
  run git commit -m "auf foo"
  [ "$status" -eq 0 ] || { echo "FEHLER: Commit auf foo abgelehnt: $output" >&3; return 1; }
  [ "$(git rev-parse --abbrev-ref HEAD)" = "foo" ]
  git cat-file -e "HEAD:foo.txt" || { echo "FEHLER: foo.txt nicht im Commit." >&3; return 1; }
}

@test "TASK-102: 090-main-commit-guard existiert und ist ausfuehrbar, 010-prevent-main-commit ist entfernt" {
  local guard="$PROJECT_PRE_COMMIT/090-main-commit-guard"
  local old="$PROJECT_PRE_COMMIT/010-prevent-main-commit"
  [ -f "$guard" ] || { echo "FEHLER: $guard fehlt (TASK-102 verlangt den neuen Guard)." >&3; return 1; }
  [ -x "$guard" ] || { echo "FEHLER: $guard ist nicht ausfuehrbar." >&3; return 1; }
  [ ! -e "$old" ] || { echo "FEHLER: $old existiert noch; der Guard soll nur als 090-main-commit-guard leben." >&3; return 1; }
}

@test "TASK-102: (e) Commit auf detached HEAD wird zugelassen" {
  git checkout -q --detach
  stage_file detached.txt
  run git commit -m "auf detached HEAD"
  [ "$status" -eq 0 ] || { echo "FEHLER: Commit auf detached HEAD abgelehnt: $output" >&3; return 1; }
  # Weiterhin detached, kein Branch-Wechsel durch den Hook.
  [ -z "$(git symbolic-ref --quiet --short HEAD || true)" ] \
    || { echo "FEHLER: HEAD ist nach dem Commit nicht mehr detached." >&3; return 1; }
  git cat-file -e "HEAD:detached.txt" || { echo "FEHLER: detached.txt nicht im Commit." >&3; return 1; }
}

@test "TASK-102: (f) direkter Commit auf main im verknuepften Worktree wird abgelehnt" {
  # Haupt-Checkout gibt main frei; der verknuepfte Worktree checkt main aus.
  # core.hooksPath ist absolut und gilt damit auch im Worktree.
  git checkout -q --detach
  git worktree add -q "$FIXTURE/wt" main
  local head_before
  head_before="$(git -C "$FIXTURE/wt" rev-parse HEAD)"
  printf 'x\n' > "$FIXTURE/wt/direkt.txt"
  git -C "$FIXTURE/wt" add direkt.txt
  run git -C "$FIXTURE/wt" commit -m "direkt im worktree auf main"
  [ "$status" -ne 0 ] || { echo "FEHLER: direkter Commit auf main im Worktree wurde erlaubt: $output" >&3; return 1; }
  # Kein Commit entstanden: HEAD im Worktree unveraendert.
  [ "$(git -C "$FIXTURE/wt" rev-parse HEAD)" = "$head_before" ] \
    || { echo "FEHLER: HEAD im Worktree hat sich trotz Ablehnung geaendert." >&3; return 1; }
  [[ "$output" == *main* ]] || { echo "FEHLER: Meldung erwaehnt main nicht: $output" >&3; return 1; }
}

@test "TASK-102: (g) Merge-Commit auf main im verknuepften Worktree wird zugelassen" {
  git checkout -q -b feature-wt
  stage_file wt-merge.txt
  run git commit -m "auf feature-wt"
  [ "$status" -eq 0 ] || { echo "FEHLER: Feature-Commit scheiterte: $output" >&3; return 1; }
  git checkout -q --detach
  git worktree add -q "$FIXTURE/wt" main
  git -C "$FIXTURE/wt" merge -q --no-commit --no-ff feature-wt
  # MERGE_HEAD liegt im worktree-eigenen Git-Dir; der Guard muss es dort
  # aufloesen (git rev-parse --git-path), nicht im Common Dir.
  git -C "$FIXTURE/wt" rev-parse -q --verify MERGE_HEAD >/dev/null \
    || { echo "FEHLER: MERGE_HEAD fehlt vor dem Merge-Commit im Worktree." >&3; return 1; }
  run git -C "$FIXTURE/wt" commit -m "Merge feature-wt nach main im Worktree"
  [ "$status" -eq 0 ] || { echo "FEHLER: Merge-Commit auf main im Worktree abgelehnt: $output" >&3; return 1; }
  [ "$(git -C "$FIXTURE/wt" branch --show-current)" = "main" ]
  # Merge-Commit mit zwei Eltern, kein Fast-Forward.
  [ "$(git -C "$FIXTURE/wt" rev-list --parents -n 1 HEAD | wc -w)" -eq 3 ] \
    || { echo "FEHLER: HEAD im Worktree ist kein Merge-Commit mit zwei Eltern." >&3; return 1; }
}
