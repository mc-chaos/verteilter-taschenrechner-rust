# Linting: shellcheck tests/unit/compose_helpers.bash
# Testing: bats tests/unit
# Frameworks: bats, python3, pyyaml
#
# Shared helpers for the compose-stack tests of TASK-19.
#
# Every helper checks the confirmed target state against the contract in
# docs/SPECS.md §5, §6 and §7, docs/architecture.md, docs/observability.md
# and docs/security.md. A missing file, key or value makes the calling test
# red; negative checks first prove that their target exists.

setup_compose_paths() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  COMPOSE="$ROOT/podman-compose.yml"
  # shellcheck disable=SC2034 # used by the sourcing .bats files
  DB_DIR="$ROOT/services/db"
  # shellcheck disable=SC2034 # used by the sourcing .bats files
  OTEL_DIR="$ROOT/services/otel"
}

fail() {
  echo "FEHLGESCHLAGEN: $*" >&3
  return 1
}

required_file() {
  [ -f "$1" ] || fail "Datei fehlt: $1"
}

# yaml_value <file> <dotted.path>: prints a scalar, one list item per line
# (in document order) or a compact JSON object. Exits 1 if the path is absent.
yaml_value() {
  local file="$1" path="$2"
  required_file "$file" || return 1
  python3 - "$file" "$path" <<'PY'
import json
import sys

import yaml

with open(sys.argv[1], encoding="utf-8") as fh:
    cur = yaml.safe_load(fh)

missing = object()
for part in sys.argv[2].split("."):
    if part == "":
        continue
    if isinstance(cur, list):
        try:
            cur = cur[int(part)]
        except (IndexError, ValueError):
            cur = missing
    elif isinstance(cur, dict):
        cur = cur.get(part, missing)
    else:
        cur = missing
    if cur is missing:
        sys.exit(1)

if isinstance(cur, bool):
    print("true" if cur else "false")
elif cur is None:
    print("null")
elif isinstance(cur, list):
    for item in cur:
        print(item)
elif isinstance(cur, dict):
    print(json.dumps(cur, sort_keys=True))
else:
    print(cur)
PY
}

# yaml_keys <file> <dotted.path>: sorted key names of a mapping.
yaml_keys() {
  local file="$1" path="$2"
  required_file "$file" || return 1
  python3 - "$file" "$path" <<'PY'
import sys

import yaml

with open(sys.argv[1], encoding="utf-8") as fh:
    cur = yaml.safe_load(fh)
for part in sys.argv[2].split("."):
    if part:
        cur = cur[part]
if not isinstance(cur, dict):
    sys.exit(1)
print("\n".join(sorted(cur)))
PY
}

assert_yaml_value() {
  local file="$1" path="$2" expected="$3" actual
  actual="$(yaml_value "$file" "$path")" \
    || { fail "YAML-Pfad fehlt: $path (erwartet: $expected)"; return 1; }
  [ "$actual" = "$expected" ] \
    || { fail "$path = '$actual', erwartet '$expected'"; return 1; }
}

assert_yaml_matches() {
  local file="$1" path="$2" regex="$3" actual
  actual="$(yaml_value "$file" "$path")" \
    || { fail "YAML-Pfad fehlt: $path (erwartet Muster: $regex)"; return 1; }
  grep -qE -- "$regex" <<<"$actual" \
    || { fail "$path = '$actual', erwartet Muster '$regex'"; return 1; }
}

assert_yaml_absent() {
  local file="$1" path="$2" actual
  if actual="$(yaml_value "$file" "$path")"; then
    fail "$path ist vorhanden ('$actual'), darf es aber nicht sein"
    return 1
  fi
}

compose_value() {
  yaml_value "$COMPOSE" "$1"
}

assert_compose_value() {
  assert_yaml_value "$COMPOSE" "$1" "$2"
}

assert_compose_matches() {
  assert_yaml_matches "$COMPOSE" "$1" "$2"
}

assert_compose_absent() {
  assert_yaml_absent "$COMPOSE" "$1"
}

assert_compose_keys() {
  local path="$1" expected="$2" actual
  actual="$(yaml_keys "$COMPOSE" "$path")" \
    || { fail "YAML-Pfad fehlt oder ist keine Map: $path"; return 1; }
  [ "$actual" = "$expected" ] \
    || { fail "$path-Schluessel = '$actual', erwartet '$expected'"; return 1; }
}

# assert_file_contains <file> <exact text>
assert_file_contains() {
  local file="$1" needle="$2"
  required_file "$file" || return 1
  grep -qF -- "$needle" "$file" \
    || { fail "In $file fehlt: $needle"; return 1; }
}

# assert_file_matches <file> <extended regex>
assert_file_matches() {
  local file="$1" regex="$2"
  required_file "$file" || return 1
  grep -qE -- "$regex" "$file" \
    || { fail "In $file fehlt Muster: $regex"; return 1; }
}

# service_has_network <service> <network>: exact membership in the list form
# or as a key of the mapping form (networks with aliases).
assert_service_network() {
  local service="$1" network="$2" networks
  networks="$(compose_value "services.$service.networks")" \
    || { fail "services.$service.networks fehlt"; return 1; }
  if grep -qxF -- "$network" <<<"$networks"; then
    return 0
  fi
  python3 -c 'import json, sys; sys.exit(0 if sys.argv[2] in json.loads(sys.argv[1]) else 1)' \
    "$networks" "$network" 2>/dev/null \
    || { fail "$service ist nicht in $network (Netze: $networks)"; return 1; }
}

# Every service must carry the two hardening markers.
assert_service_hardened() {
  local service="$1"
  assert_compose_value "services.$service.cap_drop.0" "ALL" || return 1
  assert_compose_value "services.$service.security_opt.0" "no-new-privileges:true" \
    || return 1
}

assert_service_read_only() {
  local service="$1"
  assert_compose_value "services.$service.read_only" "true" || return 1
}

assert_service_no_host_port() {
  local service="$1"
  assert_compose_absent "services.$service.ports" || return 1
}
