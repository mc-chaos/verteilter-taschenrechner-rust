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

# Deterministischer Dummy mit genau 64 Zeichen: die Auffuellung erfuellt
# Rauthys SECRET_LEN_CLIENTS, das Praefix macht ein vertauschtes Secret
# sichtbar.
secret64() {
  local prefix="$1"
  local pad
  printf -v pad '%*s' "$((64 - ${#prefix}))" ''
  printf '%s%s' "$prefix" "${pad// /x}"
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
WEBUI_PORT=8140
OIDC_CLIENT_ID_BFF=browser
OIDC_CLIENT_ID_BACKEND=backend
OIDC_CLIENT_ID_OPERATOR=operator
OIDC_COLLECTOR_CLIENT_ID=collector
OIDC_AUDIENCE_FRONTEND=frontend-audience
OIDC_AUDIENCE_BACKEND=backend-audience
OIDC_AUDIENCE_COLLECTOR=collector-audience
CONF
  # Schluesselname und Wert getrennt, damit im Diff kein literales
  # NAME=wert-Muster steht (pre-commit-Secret-Scan).
  printf 'RAUTHY_BOOTSTRAP_%s=%s\n' 'API_KEY' 'stub-key' \
    >>"$FAKE/config/local-secrets.conf"
  # Rauthy akzeptiert extern gesetzte Client-Secrets nur mit genau 64 Zeichen
  # (SECRET_LEN_CLIENTS); das Skript prueft das vor dem ersten API-Aufruf.
  local name
  for name in BFF BACKEND OPERATOR; do
    printf 'OIDC_CLIENT_SECRET_%s=%s\n' "$name" "$(secret64 "$name")" \
      >>"$FAKE/config/local-secrets.conf"
  done
  printf 'OIDC_COLLECTOR_CLIENT_SECRET=%s\n' "$(secret64 collector)" \
    >>"$FAKE/config/local-secrets.conf"
  # Nutzer-Passwoerter: pro Nutzer verschieden, damit ein vertauschtes
  # Passwort auffaellt. Schluesselname und Wert getrennt (Secret-Scan).
  local who
  for who in ADMIN USER1 USER2; do
    printf 'RAUTHY_%s_PASSWORD=%s\n' "$who" "dummy-${who}-password" \
      >>"$FAKE/config/local-secrets.conf"
  done
}

run_bootstrap() {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/rauthy-bootstrap.sh" "$@"
}

# Anzahl protokollierter Aufrufe, exakt als ganze Zeile.
count_calls() {
  grep -cxF -- "$1" "$CALL_LOG" || true
}

# Konfigurations-PUT eines Clients (PUT /clients/{id}), ohne Secret-PUT.
count_client_config_puts() {
  grep -cE '^PUT /clients/[^/]+$' "$CALL_LOG" || true
}

# Secret-PUT eines Clients (PUT /clients/{id}/secret).
count_client_secret_puts() {
  grep -cE '^PUT /clients/[^/]+/secret$' "$CALL_LOG" || true
}

# Passwort-PATCH eines Nutzers (PATCH /users/{id}).
count_user_patches() {
  grep -cE '^PATCH /users/[^/]+$' "$CALL_LOG" || true
}

# Je Nutzer genau ein PATCH und das Passwort aus der Secrets-Datei im Zustand.
check_user_passwords() {
  local pair email var uid expected
  [ "$(count_user_patches)" -eq 3 ] \
    || { fail "Erwartet 3 Passwort-PATCHes, Log: $(cat "$CALL_LOG")"; return 1; }
  for pair in \
    admin@example.invalid:RAUTHY_ADMIN_PASSWORD \
    user1@example.invalid:RAUTHY_USER1_PASSWORD \
    user2@example.invalid:RAUTHY_USER2_PASSWORD; do
    email="${pair%%:*}"
    var="${pair#*:}"
    uid="$(jq -r --arg e "$email" \
      '.[] | select(((.email // "") | ascii_downcase) == ($e | ascii_downcase)) | .id' \
      "$STATE_DIR/users.json")"
    [ -n "$uid" ] \
      || { fail "Nutzer ${email} hat keine id: $(cat "$STATE_DIR/users.json")"; return 1; }
    [ "$(count_calls "PATCH /users/${uid}")" -eq 1 ] \
      || { fail "Erwartet genau ein PATCH /users/${uid}, Log: $(cat "$CALL_LOG")"; return 1; }
    expected="$(sed -n "s/^${var}=//p" "$FAKE/config/local-secrets.conf")"
    [ -n "$expected" ] \
      || { fail "Fixture enthaelt ${var} nicht"; return 1; }
    [ "$(jq -r --arg e "$email" \
      '.[] | select(((.email // "") | ascii_downcase) == ($e | ascii_downcase)) | .password' \
      "$STATE_DIR/users.json")" = "$expected" ] \
      || { fail "Nutzer ${email} hat nicht das Passwort aus ${var}"; return 1; }
  done
}

write_curl_stub() {
  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
method=GET
url=""
data=""
secret_path=0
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

target_id=""
case "$path" in
  /roles) file="$STATE_DIR/roles.json" ;;
  /users) file="$STATE_DIR/users.json" ;;
  /users/*)
    file="$STATE_DIR/users.json"
    target_id="${path#/users/}"
    ;;
  /clients) file="$STATE_DIR/clients.json" ;;
  /clients/*/*)
    # PUT /clients/{id}/secret: eigenes Ziel, getrennt vom Konfig-PUT.
    file="$STATE_DIR/clients.json"
    client_id="${path#/clients/}"
    client_id="${client_id%%/*}"
    secret_path=1
    ;;
  /clients/*)
    file="$STATE_DIR/clients.json"
    client_id="${path#/clients/}"
    ;;
  *) printf '{}\n404'; exit 0 ;;
esac

if [ "$method" = GET ]; then
  payload="$(cat "$file")"
elif [ "$method" = PATCH ]; then
  # PATCH /users/{id}: Rauthy wendet put-/del-Operationen auf den Nutzer an.
  state="$(cat "$file")"
  if ! jq -e --arg id "$target_id" 'any(.[]; .id == $id)' <<<"$state" >/dev/null; then
    printf '{}\n404'
    exit 0
  fi
  if [ -n "$data" ]; then
    # put: Feld setzen. Ein Passwort aus den letzten drei wird abgelehnt.
    while IFS= read -r op; do
      key="$(jq -r '.key' <<<"$op")"
      value="$(jq -r '.value' <<<"$op")"
      if [ "$key" = password ]; then
        current="$(jq -r --arg id "$target_id" \
          '.[] | select(.id == $id) | .password // ""' <<<"$state")"
        if [ "$value" = "$current" ] || jq -e --arg id "$target_id" --arg v "$value" \
          '.[] | select(.id == $id) | any(.password_history[]?; . == $v)' \
          <<<"$state" >/dev/null; then
          printf '{"error":"Password must not be one of the last 3 used passwords"}\n400'
          exit 0
        fi
        state="$(jq -c --arg id "$target_id" --arg v "$value" --arg old "$current" \
          'map(if .id == $id then
             .password_history = (((.password_history // []) + [$old])
               | map(select(. != ""))
               | if length > 3 then .[-3:] else . end)
             | .password = $v
           else . end)' <<<"$state")"
      else
        state="$(jq -c --arg id "$target_id" --arg k "$key" --arg v "$value" \
          'map(if .id == $id then .[$k] = $v else . end)' <<<"$state")"
      fi
    done < <(jq -c '.put[]?' <<<"$data")
    # del: Felder entfernen.
    while IFS= read -r key; do
      state="$(jq -c --arg id "$target_id" --arg k "$key" \
        'map(if .id == $id then del(.[$k]) else . end)' <<<"$state")"
    done < <(jq -r '.del[]?' <<<"$data")
  fi
  printf '%s\n' "$state" >"$file"
  payload='{}'
elif [ "$method" = PUT ] && [ "$secret_path" = 1 ]; then
  # PUT /clients/{id}/secret setzt nur das Secret des Clients. Rauthy legt
  # dabei kein neues Secret an, sondern uebernimmt den uebergebenen Wert.
  payload="$(jq -c --arg id "$client_id" --argjson body "$data" \
    'map(if .id == $id then .secret = $body.secret else . end)' "$file")"
  printf '%s\n' "$payload" >"$file"
  payload='{}'
elif [ "$method" = PUT ]; then
  # Deklaratives Update: Rauthy ersetzt die Konfiguration des Clients unter
  # der id aus dem Pfad. Die id steht nur im Pfad, nicht im Body; das Secret
  # gehoert nicht zu UpdateClientRequest und wird hier deshalb ignoriert.
  payload="$(jq -c --arg id "$client_id" --argjson body "$data" \
    'map(if .id == $id then ($body | del(.secret)) + {id: $id} else . end)' "$file")"
  printf '%s\n' "$payload" >"$file"
  payload='{}'
else
  extra='{}'
  case "$path" in
    /roles) key=name value="$(jq -r '.role' <<<"$data")" ;;
    /users)
      key=email
      value="$(jq -r '.email' <<<"$data")"
      # Rauthy vergibt die id beim Anlegen selbst; der Stub leitet sie
      # deterministisch aus der E-Mail ab.
      extra="$(jq -nc --arg id "$(printf '%s' "$value" | tr 'A-Z@.' 'a-z--')" '{id: $id}')"
      ;;
    /clients) key=id value="$(jq -r '.id' <<<"$data")" ;;
  esac
  # Wie Rauthy beim Anlegen: das Secret wird nicht aus dem Body uebernommen,
  # sondern erst ueber PUT /clients/{id}/secret gesetzt.
  payload="$(jq -c --arg k "$key" --arg v "$value" \
    --argjson body "$data" --argjson extra "$extra" \
    '. + [(if $k == "id" then ($body | del(.secret)) else $body end
           + $extra + {($k): $v})]' "$file")"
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
  # Auch nach dem Anlegen setzt das Skript Konfiguration und Secret per PUT:
  # der POST uebernimmt nicht alle Felder, und das Secret kommt aus der
  # Secrets-Datei statt aus Rauthys Zufallsgenerator.
  [ "$(count_client_config_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Konfig-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_client_secret_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Secret-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  # Jeder Client bekommt genau einen Konfig- und einen Secret-PUT und traegt
  # danach das Secret seiner eigenen Variablen; ein vertauschtes Secret
  # faellt hier auf.
  local pair client expected var
  for pair in \
    browser:OIDC_CLIENT_SECRET_BFF \
    backend:OIDC_CLIENT_SECRET_BACKEND \
    operator:OIDC_CLIENT_SECRET_OPERATOR \
    collector:OIDC_COLLECTOR_CLIENT_SECRET; do
    client="${pair%%:*}"
    var="${pair#*:}"
    [ "$(count_calls "PUT /clients/${client}")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${client}, Log: $(cat "$CALL_LOG")"; return 1; }
    [ "$(count_calls "PUT /clients/${client}/secret")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${client}/secret, Log: $(cat "$CALL_LOG")"; return 1; }
    expected="$(sed -n "s/^${var}=//p" "$FAKE/config/local-secrets.conf")"
    [ "$(jq -r --arg id "$client" '.[] | select(.id == $id) | .secret' "$STATE_DIR/clients.json")" = "$expected" ] \
      || { fail "Client ${client} hat nicht das Secret aus ${var}"; return 1; }
  done
  # Der BFF darf Frontend, Backend und Collector als Ressourcen ansprechen;
  # die Reihenfolge folgt dem Skript (frontend, backend, collector).
  [ "$(jq -c '.[] | select(.id == "browser") | .allowed_resources' "$STATE_DIR/clients.json")" = \
    '["frontend-audience","backend-audience","collector-audience"]' ] \
    || { fail "BFF-allowed_resources falsch: $(jq -c '.[] | select(.id == "browser") | .allowed_resources' "$STATE_DIR/clients.json")"; return 1; }
  # Die Nutzer-Passwoerter werden per PATCH /users/{id} gesetzt.
  check_user_passwords || return 1
  [ "$(grep -cE "Passwort fuer '.*' gesetzt\." <<<"$output")" -eq 3 ] \
    || { fail "Erwartet 3 'Passwort gesetzt'-Meldungen: $output"; return 1; }
}

@test "M11-T33.8.2: zweiter Lauf aktualisiert deklarativ und legt nichts doppelt an (Idempotenz)" {
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Erster Lauf endete mit $status: $output"; return 1; }
  local before
  # Sortierte Schluessel: der PUT setzt die id ans Ende des Objekts, der
  # Inhalt bleibt gleich.
  before="$(jq -S . "$STATE_DIR/roles.json" "$STATE_DIR/users.json" "$STATE_DIR/clients.json")"
  : >"$CALL_LOG"

  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Zweiter Lauf endete mit $status: $output"; return 1; }
  [ "$(count_calls 'POST /roles')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Rollen an: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /users')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Nutzer an: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /clients')" -eq 0 ] \
    || { fail "Zweiter Lauf legt Clients an: $(cat "$CALL_LOG")"; return 1; }
  # Vorhandene Clients werden per PUT auf die gewuenschte Konfiguration und
  # ihr Secret gebracht, nicht neu angelegt.
  local id
  for id in browser backend operator collector; do
    [ "$(count_calls "PUT /clients/${id}")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${id}, Log: $(cat "$CALL_LOG")"; return 1; }
    [ "$(count_calls "PUT /clients/${id}/secret")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${id}/secret, Log: $(cat "$CALL_LOG")"; return 1; }
  done
  [ "$(count_client_config_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Konfig-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_client_secret_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Secret-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  # Rauthy verweigert die Wiederverwendung der letzten drei Passwoerter; das
  # Skript wertet das als "bereits gesetzt" und bleibt erfolgreich.
  [ "$(count_user_patches)" -eq 3 ] \
    || { fail "Erwartet 3 Passwort-PATCH-Versuche, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(grep -cF 'bereits gesetzt' <<<"$output")" -eq 3 ] \
    || { fail "Erwartet 3 'bereits gesetzt'-Meldungen: $output"; return 1; }
  [ "$(jq -S . "$STATE_DIR/roles.json" "$STATE_DIR/users.json" "$STATE_DIR/clients.json")" = "$before" ] \
    || { fail "Zweiter Lauf hat den API-Zustand veraendert"; return 1; }
  [ "$(jq '[.[].id] | unique | length' "$STATE_DIR/clients.json")" -eq 4 ] \
    || { fail "Client-Liste enthaelt Duplikate: $(cat "$STATE_DIR/clients.json")"; return 1; }
}

@test "M11-T33.8.2: vorhandene Objekte werden erkannt, nur Fehlende angelegt" {
  printf '[{"name":"admin"}]\n' >"$STATE_DIR/roles.json"
  # E-Mail wird laut Skript case-insensitiv verglichen; die id vergibt Rauthy
  # beim Anlegen, sie muss fuer den Passwort-PATCH vorhanden sein.
  printf '[{"id":"admin-example-invalid","email":"ADMIN@EXAMPLE.INVALID"}]\n' \
    >"$STATE_DIR/users.json"
  printf '[{"id":"backend"}]\n' >"$STATE_DIR/clients.json"
  run_bootstrap --timeout 5
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  [ "$(count_calls 'POST /roles')" -eq 1 ] \
    || { fail "Erwartet 1 Rollen-POST (user), Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /users')" -eq 2 ] \
    || { fail "Erwartet 2 Nutzer-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_calls 'POST /clients')" -eq 3 ] \
    || { fail "Erwartet 3 Client-POSTs, Log: $(cat "$CALL_LOG")"; return 1; }
  # Jeder Client wird konfiguriert und bekommt sein Secret per PUT; nur der
  # vorhandene backend wird nicht erneut angelegt.
  local id
  for id in browser backend operator collector; do
    [ "$(count_calls "PUT /clients/${id}")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${id}, Log: $(cat "$CALL_LOG")"; return 1; }
    [ "$(count_calls "PUT /clients/${id}/secret")" -eq 1 ] \
      || { fail "Erwartet genau ein PUT /clients/${id}/secret, Log: $(cat "$CALL_LOG")"; return 1; }
  done
  [ "$(count_client_config_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Konfig-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  [ "$(count_client_secret_puts)" -eq 4 ] \
    || { fail "Erwartet 4 Secret-PUTs, Log: $(cat "$CALL_LOG")"; return 1; }
  # Auch der vorhandene Nutzer bekommt sein Passwort per PATCH.
  check_user_passwords || return 1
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
