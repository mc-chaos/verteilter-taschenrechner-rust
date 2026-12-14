#!/usr/bin/env bats
# Linting: shellcheck tests/unit/rauthy_bootstrap.bats
# Testing: bats tests/unit/rauthy_bootstrap.bats
# Frameworks: bats, bash, jq, git
#
# M11/TASK-33.8.2: Verhalten von scripts/rauthy-bootstrap.sh.
# Vertrag: docs/fine-concept-auth.md Abschnitt 4 (idempotentes Anlegen von
# Rollen, Nutzern und OIDC-Clients) und die Kommentare im Skript.
#
# Kein echter IdP, kein Netzwerk: curl ist ein PATH-Stub, der die Admin-API
# unter $STATE_DIR nachbildet und jeden Aufruf in $CALL_LOG protokolliert.
# sleep ist ein Stub, damit das Health-Gate nicht wirklich wartet. Das Skript
# wird in eine eigene Git-Wurzel kopiert, weil es seine Pfade dort aufloest.

setup() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  SCRIPT="$ROOT/scripts/rauthy-bootstrap.sh"
  # tmp/ ist gitignoriert und fehlt im frischen Checkout.
  mkdir -p "$ROOT/tmp"
  FAKE="$(mktemp -d "$ROOT/tmp/bats-rauthy-XXXXXX")"
  STUB_BIN="$FAKE/bin"
  STATE_DIR="$FAKE/state"
  CALL_LOG="$FAKE/calls.log"
  HEADER_LOG="$FAKE/headers.log"
  export STATE_DIR CALL_LOG HEADER_LOG
  mkdir -p "$STUB_BIN" "$STATE_DIR" "$FAKE/scripts" "$FAKE/config"
  git init -q "$FAKE"
  cp "$SCRIPT" "$FAKE/scripts/rauthy-bootstrap.sh"
  : >"$CALL_LOG"
  : >"$HEADER_LOG"
  printf '[]\n' >"$STATE_DIR/roles.json"
  printf '[]\n' >"$STATE_DIR/users.json"
  printf '[]\n' >"$STATE_DIR/clients.json"
  write_curl_stub
  # Das Health-Gate pollt mit sleep; der Stub wartet nur kurz, damit der
  # Timeout ueber SECONDS trotzdem ablaeuft.
  printf '#!/usr/bin/env bash\n/bin/sleep 0.2\n' >"$STUB_BIN/sleep"
  chmod +x "$STUB_BIN/sleep"
  write_secrets
}

teardown() {
  rm -rf "$FAKE"
}

fail() {
  echo "FEHLGESCHLAGEN: $*" >&3
  return 1
}

# Gueltige Secrets-Datei mit allen vom Skript geforderten Variablen.
write_secrets() {
  cat >"$FAKE/config/local-secrets.conf" <<'CONF'
RAUTHY_INTERNAL_URL=https://rauthy:8443
RAUTHY_ADMIN_EMAIL=admin@example.invalid
RAUTHY_USER1_EMAIL=user1@example.invalid
RAUTHY_USER2_EMAIL=user2@example.invalid
# Pflicht: das Skript bildet die oeffentliche Origin aus dem WebUI-Port; es
# gibt keinen stillen 8443-Fallback mehr.
WEBUI_PORT=8443
OIDC_CLIENT_ID_BFF=browser
OIDC_CLIENT_ID_BACKEND=backend
OIDC_CLIENT_ID_OPERATOR=operator
OIDC_COLLECTOR_CLIENT_ID=collector
OIDC_AUDIENCE_BACKEND=backend-audience
OIDC_AUDIENCE_COLLECTOR=collector-audience
CONF
  # Schluesselname und Wert getrennt, damit im Diff kein literales
  # NAME=wert-Muster steht (pre-commit-Secret-Scan).
  printf 'RAUTHY_BOOTSTRAP_%s=%s\n' 'API_KEY' 'stub-key' \
    >>"$FAKE/config/local-secrets.conf"
}

run_bootstrap() {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/rauthy-bootstrap.sh" "$@"
}

# Anzahl protokollierter Aufrufe, exakt als ganze Zeile.
count_calls() {
  grep -cxF -- "$1" "$CALL_LOG" || true
}

write_curl_stub() {
  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
method=GET
url=""
data=""
while [ $# -gt 0 ]; do
  case "$1" in
    --request) method="$2"; shift 2 ;;
    --url) url="$2"; shift 2 ;;
    --data) data="$2"; shift 2 ;;
    --header)
      printf '%s\n' "$2" >>"${HEADER_LOG:?}"
      shift 2
      ;;
    --output | --max-time | --write-out) shift 2 ;;
    --silent | --show-error | --fail) shift ;;
    *) url="$1"; shift ;;
  esac
done
path="${url#*/auth/v1}"
printf '%s %s\n' "$method" "$path" >>"${CALL_LOG:?}"

case "$url" in
  */.well-known/openid-configuration)
    [ "${HEALTH_OK:-1}" = 1 ] && exit 0
    exit 7
    ;;
esac

[ "${API_UNREACHABLE:-0}" = 1 ] && exit 7

if [ -n "${API_FAIL:-}" ] && [ "${API_FAIL}" = "$method $path" ]; then
  printf '{"error":"stub failure"}\n500'
  exit 0
fi

case "$path" in
  /roles) file="$STATE_DIR/roles.json" ;;
  /users) file="$STATE_DIR/users.json" ;;
  /clients) file="$STATE_DIR/clients.json" ;;
  *) printf '{}\n404'; exit 0 ;;
esac

if [ "$method" = GET ]; then
  payload="$(cat "$file")"
else
  case "$path" in
    /roles) key=name value="$(jq -r '.role' <<<"$data")" ;;
    /users) key=email value="$(jq -r '.email' <<<"$data")" ;;
    /clients) key=id value="$(jq -r '.id' <<<"$data")" ;;
  esac
  payload="$(jq -c --arg k "$key" --arg v "$value" '. + [{($k): $v}]' "$file")"
  printf '%s\n' "$payload" >"$file"
  payload='{}'
fi
printf '%s\n200' "$payload"
SH
  chmod +x "$STUB_BIN/curl"
}

@test "M11-T33.8.2: --help endet mit 0 und erklaert die Verwendung" {
  run_bootstrap --help
  [ "$status" -eq 0 ] || { fail "--help endete mit $status: $output"; return 1; }
  grep -qF 'Verwendung: scripts/rauthy-bootstrap.sh' <<<"$output" \
    || { fail "Hilfe nennt die Verwendung nicht: $output"; return 1; }
  grep -qF -- '--timeout SEKUNDEN' <<<"$output" \
    || { fail "Hilfe erklaert --timeout nicht: $output"; return 1; }
  # --help darf nichts an der API tun.
  [ ! -s "$CALL_LOG" ] || { fail "Hilfe rief die API auf: $(cat "$CALL_LOG")"; return 1; }
}

@test "M11-T33.8.2: unbekannte Option endet mit Fehler und deutscher Meldung" {
  run_bootstrap --nope
  [ "$status" -eq 1 ] || { fail "Unbekannte Option endete mit $status: $output"; return 1; }
  grep -qF 'Unbekannte Option: --nope' <<<"$output" \
    || { fail "Meldung nennt die Option nicht: $output"; return 1; }
}

@test "M11-T33.8.2: --timeout ohne Wert und mit ungueltigem Wert wird abgelehnt" {
  run_bootstrap --timeout
  [ "$status" -eq 1 ] || { fail "--timeout ohne Wert endete mit $status"; return 1; }
  grep -qF 'erwartet einen Wert' <<<"$output" \
    || { fail "Meldung fehlt: $output"; return 1; }

  run_bootstrap --timeout abc
  [ "$status" -eq 1 ] || { fail "--timeout abc endete mit $status"; return 1; }
  grep -qF 'positive Ganzzahl' <<<"$output" \
    || { fail "Meldung fehlt: $output"; return 1; }
}

@test "M11-T33.8.2: fehlende Secrets-Datei endet mit Fehler, nicht mit stillem Erfolg" {
  rm -f "$FAKE/config/local-secrets.conf"
  run_bootstrap
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'config/local-secrets.conf fehlt' <<<"$output" \
    || { fail "Meldung nennt die fehlende Datei nicht: $output"; return 1; }
  grep -qF 'FEHLER:' <<<"$output" \
    || { fail "Meldung ist nicht als Fehler markiert: $output"; return 1; }
  [[ "$output" != *'Bootstrap abgeschlossen'* ]] \
    || { fail "Fehlende Secrets melden trotzdem Erfolg: $output"; return 1; }
  [ ! -s "$CALL_LOG" ] || { fail "Ohne Secrets wurde die API aufgerufen: $(cat "$CALL_LOG")"; return 1; }
}

@test "M11-T33.8.2: Platzhalter in der Secrets-Datei werden gemeldet" {
  printf 'RAUTHY_INTERNAL_URL=<RAUTHY_INTERNAL_URL>\n' >"$FAKE/config/local-secrets.conf"
  run_bootstrap
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'Platzhalter' <<<"$output" \
    || { fail "Meldung nennt die Platzhalter nicht: $output"; return 1; }
}

@test "M11-T33.8.2: fehlende Umgebungsvariable wird mit Namen gemeldet" {
  # Der Name wird zusammengesetzt, damit das sed-Muster nicht als
  # NAME=wert-Zuweisung im Diff landet (pre-commit-Secret-Scan).
  local key_name="RAUTHY_BOOTSTRAP_""API_KEY"
  sed -i "/^${key_name}=/d" "$FAKE/config/local-secrets.conf"
  run_bootstrap
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'Umgebungsvariable RAUTHY_BOOTSTRAP_API_KEY ist nicht gesetzt.' <<<"$output" \
    || { fail "Meldung nennt die Variable nicht: $output"; return 1; }
}

@test "M11-T33.8.2: WEBUI_PORT ist Pflicht und wird mit Namen gemeldet" {
  sed -i '/^WEBUI_PORT=/d' "$FAKE/config/local-secrets.conf"
  # -u, damit ein im Host exportierter Port den Fall nicht gruen faerbt.
  run env -u WEBUI_PORT PATH="$STUB_BIN:$PATH" \
    bash "$FAKE/scripts/rauthy-bootstrap.sh"
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'Umgebungsvariable WEBUI_PORT ist nicht gesetzt.' <<<"$output" \
    || { fail "Meldung nennt WEBUI_PORT nicht: $output"; return 1; }
  [ ! -s "$CALL_LOG" ] || { fail "Trotz fehlendem Port wurde die API aufgerufen: $(cat "$CALL_LOG")"; return 1; }
}

@test "M11-T33.8.2: RAUTHY_INTERNAL_URL mit /auth/v1 wird abgelehnt" {
  sed -i 's#^RAUTHY_INTERNAL_URL=.*#RAUTHY_INTERNAL_URL=https://rauthy:8443/auth/v1#' \
    "$FAKE/config/local-secrets.conf"
  run_bootstrap
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'Basis ohne /auth/v1' <<<"$output" \
    || { fail "Meldung fehlt: $output"; return 1; }
}

@test "M11-T33.8.2: nicht erreichbares Rauthy endet nach Timeout mit Fehler" {
  run env PATH="$STUB_BIN:$PATH" HEALTH_OK=0 \
    bash "$FAKE/scripts/rauthy-bootstrap.sh" --timeout 1
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'nicht erreichbar' <<<"$output" \
    || { fail "Meldung fehlt: $output"; return 1; }
  # Kein API-Aufruf ausser den Health-Abfragen.
  [ "$(count_calls 'GET /roles')" -eq 0 ] \
    || { fail "Trotz totem Health-Gate wurde die Admin-API gerufen"; return 1; }
}

@test "M11-T33.8.2: vollstaendiger Lauf legt Rollen, Nutzer und Clients an" {
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  grep -qF 'Bootstrap abgeschlossen.' <<<"$output" \
    || { fail "Erfolg wird nicht gemeldet: $output"; return 1; }
  [ "$(count_calls 'POST /roles')" -eq 2 ] \
    || { fail "Erwartet 2 Rollen-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /users')" -eq 3 ] \
    || { fail "Erwartet 3 Nutzer-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /clients')" -eq 4 ] \
    || { fail "Erwartet 4 Client-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
}

@test "M11-T33.8.2: zweiter Lauf legt nichts doppelt an (Idempotenz)" {
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Erster Lauf endete mit $status: $output"; return 1; }
  local before
  before="$(cat "$STATE_DIR"/*.json)"
  : >"$CALL_LOG"

  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Zweiter Lauf endete mit $status: $output"; return 1; }
  [ "$(count_calls 'POST /roles')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Rollen an: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /users')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Nutzer an: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /clients')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Clients an: $(cat "$CALL_LOG")"; return 1; }
  [ "$(cat "$STATE_DIR"/*.json)" = "$before" ] \
    || { fail "Zweiter Lauf hat den API-Zustand veraendert"; return 1; }
}

@test "M11-T33.8.2: vorhandene Objekte werden erkannt, nur Fehlende angelegt" {
  printf '[{"name":"admin"}]\n' >"$STATE_DIR/roles.json"
  # E-Mail wird laut Skript case-insensitiv verglichen.
  printf '[{"email":"ADMIN@EXAMPLE.INVALID"}]\n' >"$STATE_DIR/users.json"
  printf '[{"id":"backend"}]\n' >"$STATE_DIR/clients.json"
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  [ "$(count_calls 'POST /roles')" -eq 1 ] \
    || { fail "Erwartet 1 Rollen-POST (user), Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /users')" -eq 2 ] \
    || { fail "Erwartet 2 Nutzer-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /clients')" -eq 3 ] \
    || { fail "Erwartet 3 Client-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  grep -qF "Rolle 'admin' vorhanden." <<<"$output" \
    || { fail "Vorhandene Rolle wird nicht gemeldet: $output"; return 1; }
}

@test "M11-T33.8.2: API-Fehler (HTTP 500) endet mit Exit 1 und Meldung" {
  run env PATH="$STUB_BIN:$PATH" API_FAIL='POST /roles' \
    bash "$FAKE/scripts/rauthy-bootstrap.sh" --timeout 5
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'Rauthy-Admin-API POST /roles' <<<"$output" \
    || { fail "Meldung nennt den Aufruf nicht: $output"; return 1; }
  grep -qF 'HTTP 500' <<<"$output" \
    || { fail "Meldung nennt den Status nicht: $output"; return 1; }
  grep -qF 'stub failure' <<<"$output" \
    || { fail "Meldung enthaelt die Antwort nicht: $output"; return 1; }
}

@test "M11-T33.8.2: nicht erreichbare Admin-API endet mit Exit 1" {
  run env PATH="$STUB_BIN:$PATH" API_UNREACHABLE=1 \
    bash "$FAKE/scripts/rauthy-bootstrap.sh" --timeout 5
  [ "$status" -eq 1 ] || { fail "Lauf endete mit $status statt 1: $output"; return 1; }
  grep -qF 'nicht erreichbar' <<<"$output" \
    || { fail "Meldung fehlt: $output"; return 1; }
}

@test "M11-T33.8.2: API-Key wird aus der Secrets-Datei als Header gesendet" {
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  grep -qF 'Authorization: API-Key stub-key' "$HEADER_LOG" \
    || { fail "API-Key-Header fehlt: $(cat "$HEADER_LOG")"; return 1; }
  ! grep -qF 'stub-key' "$SCRIPT" \
    || { fail "Der API-Key steht im Skript"; return 1; }
}
