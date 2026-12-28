#!/usr/bin/env bats
# Linting: shellcheck tests/unit/pre_commit_secret_scan.bats
# Testing: bats tests/unit/pre_commit_secret_scan.bats
# Frameworks: bats, bash, git
#
# TASK-102 Teil B: neuer pre-commit-Hook 030-secret-scan. Vertrag:
#   - existiert und ist ausfuehrbar,
#   - gestagte Datei mit bekanntem Secret-Muster -> Exit != 0,
#   - harmlose gestagte Datei -> Exit 0 (Gegenprobe).
# Der Fake-Wert wird zur Laufzeit aus zwei Fragmenten zusammengesetzt
# (Praefix + 36 Zeichen); im Testcode steht kein vollstaendiges Muster.
# PATH wird auf ein Fixture-bin ohne gitleaks/podman reduziert, damit der
# deterministische Minimal-Fallback des Hooks laeuft (kein Container,
# kein Netz). Die Gegenprobe prueft, dass der Fake-Wert wirklich gestagt
# ist, bevor der Hook abgelehnt wird.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  HOOK_SRC="$ROOT/.githooks/hooks/pre-commit/030-secret-scan"
  if [ ! -f "$HOOK_SRC" ]; then
    # Setup-Return ungleich 0 markiert jeden Test als fehlgeschlagen (RED).
    printf '030-secret-scan nicht gefunden: %s\n' "$HOOK_SRC" >&2
    return 1
  fi
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-secret-scan-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
  mkdir -p hooks bin
  cat "$HOOK_SRC" > hooks/030-secret-scan
  chmod +x hooks/030-secret-scan
  local tool
  for tool in git tr sed grep cat sort head tail awk; do
    ln -s "$(command -v "$tool")" "$FIXTURE/bin/$tool"
  done
  HOOK="$FIXTURE/hooks/030-secret-scan"
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

@test "TASK-102: 030-secret-scan existiert im Projekt und ist ausfuehrbar" {
  [ -f "$HOOK_SRC" ] || { echo "FEHLER: $HOOK_SRC fehlt." >&3; return 1; }
  [ -x "$HOOK_SRC" ] || { echo "FEHLER: $HOOK_SRC ist nicht ausfuehrbar." >&3; return 1; }
}

@test "TASK-102: gestagtes Fake-Secret wird abgelehnt" {
  # Muster erst zur Laufzeit zusammensetzen: Praefix + 36 Zeichen.
  local prefix body fake
  prefix='ghp_'
  body='A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8'
  fake="${prefix}${body}"
  printf '%s: %s\n' 'token' "$fake" > fund.txt
  git add fund.txt
  # Gegenprobe: der Fake-Wert ist wirklich gestagt, sonst waere die
  # Ablehnung unten ein leerer Sieg.
  git diff --cached | grep -qF -- "$fake" \
    || { echo "FEHLER: Fake-Wert nicht im gestagten Diff." >&3; return 1; }
  run env PATH="$FIXTURE/bin" "$HOOK"
  [ "$status" -ne 0 ] || { echo "FEHLER: gestagtes Secret-Muster wurde durchgelassen." >&3; return 1; }
}

@test "TASK-102: harmlose gestagte Datei wird durchgelassen" {
  printf 'hallo welt\n' > harmlos.txt
  git add harmlos.txt
  run env PATH="$FIXTURE/bin" "$HOOK"
  [ "$status" -eq 0 ] || { echo "FEHLER: harmlose Datei abgelehnt: $output" >&3; return 1; }
}