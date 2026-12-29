#!/usr/bin/env bats
# Linting: shellcheck tests/unit/skills_review_check.bats
# Testing: bats tests/unit/skills_review_check.bats
# Frameworks: bats, bash, git
#
# TASK-103 (Abgleich _tpl_Project): scripts/skills-review-check.sh (neu)
# vergleicht skills-lock.json mit dem Review-Register docs/skills-review.md.
# Verhalten laut Spec (.tpl-reference/scripts/skills-review-check.sh):
#   - Register-Tabelle: Skill in Spalte 2 (`| \`name\` |`), Hash-12-Prefix
#     in Spalte 5, Status in Spalte 6 (awk -F'|'-Felder).
#   - -h/--help: Usage, Exit 0. Unbekannte Option: Exit 2.
#   - Ohne Register: INFO, Exit 0, auch mit --strict.
#   - Warnungen: Lock-Skill ohne Register-Eintrag; Register-Hash —/leer oder
#     abweichend vom 12-Zeichen-Prefix des computedHash; Status abgelehnt.
#   - Default: Exit 0 trotz Warnungen. --strict: Exit 1 bei Warnungen.
#   - Ohne Warnungen: OK-Zeile.
# Das Script wird per absolutem Pfad aufgerufen; cwd ist ein Fixture-Repo
# (git init, damit das Script die Wurzel ueber git aufloest). Alle
# Temporaerpfade liegen unter tmp/ (gitignoriert). Fixtures sind deterministisch.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/skills-review-check.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FIXTURE="$(mktemp -d "$ROOT/tmp/bats-skills-review-XXXXXX")"
  cd "$FIXTURE" || return 1
  git init -q .
}

teardown() {
  cd "$ROOT" || return 1
  # Aufraeumen per find -delete (rm ist fuer diese Lane gesperrt).
  if [ -n "${FIXTURE:-}" ] && [ -d "$FIXTURE" ]; then
    find "$FIXTURE" -depth -delete
  fi
}

# write_lock <name> <computedHash>: Lockfile mit genau einem Skill.
write_lock() {
  printf '{"skills":{"%s":{"computedHash":"%s"}}}\n' "$1" "$2" > skills-lock.json
}

# write_lock_two <name1> <hash1> <name2> <hash2>: Lockfile mit zwei Skills.
write_lock_two() {
  printf '{"skills":{"%s":{"computedHash":"%s"},"%s":{"computedHash":"%s"}}}\n' \
    "$1" "$2" "$3" "$4" > skills-lock.json
}

# write_register <name> <hash12> <status>: Register mit einer Tabellenzeile.
# Spalten wie in _tpl_Project: Skill | Quelle | Lizenz | Hash | Status | ...
write_register() {
  mkdir -p docs
  cat > docs/skills-review.md <<EOF
# Skill-Review

| Skill | Quelle | Lizenz | Hash (skills-lock.json) | Status | Geprüft am | Anmerkungen |
| --- | --- | --- | --- | --- | --- | --- |
| \`$1\` | tpl | MIT | \`$2\` | $3 | 2026-01-01 | Fixture |
EOF
}

# Deterministischer Hash: 12-Zeichen-Prefix ist 0123456789ab.
HASH_FULL="0123456789abcdef0123456789abcdef"
HASH_PREFIX="0123456789ab"

@test "TASK-103: scripts/skills-review-check.sh existiert, ist ausfuehrbar und bash -n ist sauber" {
  [ -f "$SCRIPT" ] || { echo "FEHLER: $SCRIPT fehlt (TASK-103 verlangt das neue Skript)." >&3; return 1; }
  [ -x "$SCRIPT" ] || { echo "FEHLER: $SCRIPT ist nicht ausfuehrbar." >&3; return 1; }
  run bash -n "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: bash -n meldet Syntaxfehler: $output" >&3; return 1; }
}

@test "TASK-103: --help und -h zeigen Usage und enden mit Exit 0" {
  run bash "$SCRIPT" --help
  [ "$status" -eq 0 ] || { echo "FEHLER: --help endet mit Exit $status: $output" >&3; return 1; }
  [[ "$output" == *"skills-review-check.sh"* ]] || { echo "FEHLER: Usage nennt das Skript nicht: $output" >&3; return 1; }
  [[ "$output" == *"--strict"* ]] || { echo "FEHLER: Usage nennt --strict nicht: $output" >&3; return 1; }
  run bash "$SCRIPT" -h
  [ "$status" -eq 0 ] || { echo "FEHLER: -h endet mit Exit $status: $output" >&3; return 1; }
  [[ "$output" == *"skills-review-check.sh"* ]] || { echo "FEHLER: -h zeigt keine Usage: $output" >&3; return 1; }
}

@test "TASK-103: unbekannte Option endet mit Exit 2 und benennt die Option" {
  run bash "$SCRIPT" --bogus
  [ "$status" -eq 2 ] || { echo "FEHLER: erwarteter Exit 2, erhalten $status: $output" >&3; return 1; }
  [[ "$output" == *"--bogus"* ]] || { echo "FEHLER: Meldung benennt die unbekannte Option nicht: $output" >&3; return 1; }
}

@test "TASK-103: ohne Register Exit 0 mit INFO, auch mit --strict" {
  write_lock alpha "$HASH_FULL"
  [ ! -f docs/skills-review.md ] || { echo "FEHLER: Fixture darf kein Register enthalten." >&3; return 1; }
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: ohne Register endet der Default-Lauf mit Exit $status: $output" >&3; return 1; }
  [[ "$output" == *"INFO"* ]] || { echo "FEHLER: ohne Register fehlt der INFO-Hinweis: $output" >&3; return 1; }
  [[ "$output" != *"WARN"* ]] || { echo "FEHLER: ohne Register darf es keine Warnung geben: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 0 ] || { echo "FEHLER: ohne Register endet --strict mit Exit $status (Spec: 0): $output" >&3; return 1; }
}

@test "TASK-103: konsistentes Fixture endet mit Exit 0 und OK-Zeile, auch mit --strict" {
  write_lock alpha "$HASH_FULL"
  write_register alpha "$HASH_PREFIX" bestanden
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: konsistentes Fixture endet mit Exit $status: $output" >&3; return 1; }
  [[ "$output" == *"OK"* ]] || { echo "FEHLER: OK-Zeile fehlt: $output" >&3; return 1; }
  [[ "$output" != *"WARN"* ]] || { echo "FEHLER: konsistentes Fixture erzeugt eine Warnung: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 0 ] || { echo "FEHLER: konsistentes Fixture endet mit --strict Exit $status: $output" >&3; return 1; }
  [[ "$output" != *"WARN"* ]] || { echo "FEHLER: --strict erzeugt Warnung im konsistenten Fixture: $output" >&3; return 1; }
}

@test "TASK-103: Lock-Skill ohne Register-Eintrag warnt; Default Exit 0, --strict Exit 1" {
  write_lock_two alpha "$HASH_FULL" beta "$HASH_FULL"
  write_register alpha "$HASH_PREFIX" bestanden
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: Default trotz Warnung nicht Exit 0: $status: $output" >&3; return 1; }
  [[ "$output" == *"WARN"* ]] || { echo "FEHLER: fehlender Register-Eintrag erzeugt keine Warnung: $output" >&3; return 1; }
  [[ "$output" == *"beta"* ]] || { echo "FEHLER: Warnung benennt den Skill beta nicht: $output" >&3; return 1; }
  [[ "$output" == *"Register"* ]] || { echo "FEHLER: Warnung nennt das Register nicht: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: --strict bei fehlendem Eintrag nicht Exit 1: $status: $output" >&3; return 1; }
  [[ "$output" == *"beta"* ]] || { echo "FEHLER: --strict-Warnung benennt beta nicht: $output" >&3; return 1; }
}

@test "TASK-103: abweichender Register-Hash warnt; Default Exit 0, --strict Exit 1" {
  write_lock alpha "$HASH_FULL"
  write_register alpha "ffffffffffff" bestanden
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: Default trotz Hash-Warnung nicht Exit 0: $status: $output" >&3; return 1; }
  [[ "$output" == *"WARN"* ]] || { echo "FEHLER: abweichender Hash erzeugt keine Warnung: $output" >&3; return 1; }
  [[ "$output" == *"alpha"* ]] || { echo "FEHLER: Warnung benennt den Skill alpha nicht: $output" >&3; return 1; }
  [[ "$output" == *"Hash"* ]] || { echo "FEHLER: Warnung nennt den Hash nicht: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: --strict bei Hash-Abweichung nicht Exit 1: $status: $output" >&3; return 1; }
}

@test "TASK-103: Register-Hash — (ohne Hash) warnt; --strict Exit 1" {
  write_lock alpha "$HASH_FULL"
  write_register alpha "—" bestanden
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: Default trotz Hash-Warnung nicht Exit 0: $status: $output" >&3; return 1; }
  [[ "$output" == *"WARN"* ]] || { echo "FEHLER: Register ohne Hash erzeugt keine Warnung: $output" >&3; return 1; }
  [[ "$output" == *"alpha"* ]] || { echo "FEHLER: Warnung benennt den Skill alpha nicht: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: --strict bei fehlendem Register-Hash nicht Exit 1: $status: $output" >&3; return 1; }
}

@test "TASK-103: Status abgelehnt warnt; Default Exit 0, --strict Exit 1" {
  write_lock alpha "$HASH_FULL"
  write_register alpha "$HASH_PREFIX" abgelehnt
  run bash "$SCRIPT"
  [ "$status" -eq 0 ] || { echo "FEHLER: Default trotz abgelehnt nicht Exit 0: $status: $output" >&3; return 1; }
  [[ "$output" == *"WARN"* ]] || { echo "FEHLER: Status abgelehnt erzeugt keine Warnung: $output" >&3; return 1; }
  [[ "$output" == *"alpha"* ]] || { echo "FEHLER: Warnung benennt den Skill alpha nicht: $output" >&3; return 1; }
  [[ "$output" == *"abgelehnt"* ]] || { echo "FEHLER: Warnung nennt abgelehnt nicht: $output" >&3; return 1; }
  run bash "$SCRIPT" --strict
  [ "$status" -eq 1 ] || { echo "FEHLER: --strict bei abgelehnt nicht Exit 1: $status: $output" >&3; return 1; }
}