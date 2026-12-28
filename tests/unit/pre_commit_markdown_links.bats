#!/usr/bin/env bats
# Linting: shellcheck tests/unit/pre_commit_markdown_links.bats
# Testing: bats tests/unit/pre_commit_markdown_links.bats
# Frameworks: bats, bash, git, python3
#
# TASK-102 Teil B: neuer pre-commit-Hook 050-markdown-links. Vertrag:
#   - existiert und ist ausfuehrbar,
#   - bei gestagten *.md ausserhalb .agents/ prueft er die relativen Links
#     ueber scripts/check-relative-links.py im Repo-Wurzelverzeichnis
#     (Pfad relativ zu git rev-parse --show-toplevel, damit das Fixture
#     funktioniert),
#   - gestagte Markdown-Datei mit totem relativem Link -> Exit != 0,
#   - keine gestagten Markdown-Dateien -> Exit 0.
# Hook und check-relative-links.py werden in ein Fixture-Repo unter tmp/
# kopiert; der Hook wird dort direkt aufgerufen (cwd = Repo-Wurzel).
# check-relative-links.py prueft alle versionierten Markdown-Dateien; eine
# frisch gestagte Datei steht im Index und wird damit erfasst.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK_SRC="$ROOT/.githooks/hooks/pre-commit/050-markdown-links"
  PY_SRC="$ROOT/scripts/check-relative-links.py"
  if [ ! -f "$HOOK_SRC" ]; then
    # Setup-Return ungleich 0 markiert jeden Test als fehlgeschlagen (RED).
    printf '050-markdown-links nicht gefunden: %s\n' "$HOOK_SRC" >&2
    return 1
  fi
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-md-links-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  mkdir -p .githooks/hooks/pre-commit scripts
  cat "$HOOK_SRC" > .githooks/hooks/pre-commit/050-markdown-links
  chmod +x .githooks/hooks/pre-commit/050-markdown-links
  cat "$PY_SRC" > scripts/check-relative-links.py
  HOOK="$FIXTURE/.githooks/hooks/pre-commit/050-markdown-links"
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

@test "TASK-102: 050-markdown-links existiert im Projekt und ist ausfuehrbar" {
  [ -f "$HOOK_SRC" ] || { echo "FEHLER: $HOOK_SRC fehlt." >&3; return 1; }
  [ -x "$HOOK_SRC" ] || { echo "FEHLER: $HOOK_SRC ist nicht ausfuehrbar." >&3; return 1; }
}

@test "TASK-102: gestagte Markdown-Datei mit gueltigem relativem Link -> Exit 0" {
  mkdir -p docs
  printf '# A\n\n[b](b.md)\n' > docs/a.md
  printf '# B\n' > docs/b.md
  git add docs/a.md docs/b.md
  run "$HOOK"
  [ "$status" -eq 0 ] || { echo "FEHLER: gueltige Markdown-Datei abgelehnt: $output" >&3; return 1; }
}

@test "TASK-102: gestagte Markdown-Datei mit totem relativem Link -> Exit != 0" {
  mkdir -p docs
  printf '# A\n\n[tot](missing.md)\n' > docs/a.md
  git add docs/a.md
  run "$HOOK"
  [ "$status" -ne 0 ] || { echo "FEHLER: toter relativer Link wurde durchgelassen: $output" >&3; return 1; }
  [[ "$output" == *"missing.md"* ]] || { echo "FEHLER: Meldung nennt das tote Linkziel nicht: $output" >&3; return 1; }
}

@test "TASK-102: keine gestagten Markdown-Dateien -> Exit 0" {
  printf 'x\n' > notes.txt
  git add notes.txt
  run "$HOOK"
  [ "$status" -eq 0 ] || { echo "FEHLER: Hook scheitert ohne gestagte Markdown-Dateien: $output" >&3; return 1; }
}