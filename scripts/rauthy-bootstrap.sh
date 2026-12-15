#!/usr/bin/env bash
# Linting: shellcheck scripts/rauthy-bootstrap.sh
# Testing: scripts/rauthy-bootstrap.sh --help
# Frameworks: shellcheck, curl, jq
#
# Idempotentes Rauthy-Bootstrap ueber die Admin-API: Rollen `admin` und `user`,
# die Nutzer `admin` (Rolle admin), `user1` und `user2` (Rolle user) sowie die
# OIDC-Clients Browser/BFF, Backend, Operator und Collector. Rollen und Nutzer
# werden per GET erkannt und nicht erneut angelegt. OIDC-Clients werden per PUT
# auf die gewuenschte Konfiguration gebracht, inklusive des Client-Secrets aus
# config/local-secrets.conf: Rauthy erzeugt sonst ein eigenes Secret, das von
# dem Wert im Stack abweicht (client_credentials endet dann mit HTTP 401).
#
# Authentifizierung: API-Key im Header `Authorization: API-Key <secret>`.
# Der Key braucht Lesen/Anlegen fuer Rollen und Nutzer, Lesen/Anlegen/
# Aktualisieren fuer Clients und Aktualisieren fuer Client-Secrets. Der Key und
# alle uebrigen Werte kommen ausschliesslich aus der Umgebung beziehungsweise
# config/local-secrets.conf, nie aus diesem Skript.
#
# TLS: die interne Rauthy-Strecke nutzt ein step-ca-Zertifikat. Ist
# OIDC_CA_CERT_PATH gesetzt, wird sie mit `curl --cacert` geprueft; sonst
# vertraut curl dem System-Truststore oder CURL_CA_BUNDLE/SSL_CERT_FILE.
# Dieses Skript verwendet bewusst kein `curl -k`.
#
# Vor dem ersten API-Aufruf wartet das Skript auf den OIDC-Discovery-Endpunkt
# von Rauthy. Ein Timeout oder eine Fehlerantwort der API beendet es mit
# Exit-Code 1 und einer Meldung auf stderr. RAUTHY_INTERNAL_URL ist nur im
# Compose-Netz aufloesbar; `--via-compose` startet das Skript deshalb in einem
# fluechtigen step-ca-Container (bash, curl, jq) im auth_net. Ohne die Option
# muss das Skript dort laufen, wo RAUTHY_INTERNAL_URL aufloesbar ist
# (Compose-Netz oder podman exec).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# In einem Container gibt es kein git; der Aufrufer uebergibt dann GIT_ROOT.
if [[ -n "${GIT_ROOT:-}" ]]; then
  GIT_ROOT="$(cd "${GIT_ROOT}" && pwd -P)"
else
  GIT_ROOT="$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel)"
fi
# Die lokalen Secrets gehoeren zum Projekt, nicht zum Worktree: Ein Worktree
# hat keine eigene config/local-secrets.conf. MAIN_ROOT ist die Git-Wurzel des
# gemeinsamen Repositories (im Haupt-Checkout identisch mit GIT_ROOT).
COMMON_DIR="$(git -C "${GIT_ROOT}" rev-parse --git-common-dir 2>/dev/null || true)"
if [[ -n "${COMMON_DIR}" ]]; then
  case "${COMMON_DIR}" in
    /*) ;;
    *) COMMON_DIR="${GIT_ROOT}/${COMMON_DIR}" ;;
  esac
  MAIN_ROOT="$(cd "${COMMON_DIR}/.." && pwd -P)"
else
  MAIN_ROOT="${GIT_ROOT}"
fi
readonly SCRIPT_DIR GIT_ROOT MAIN_ROOT
readonly SECRETS_FILE="${MAIN_ROOT}/config/local-secrets.conf"
readonly HEALTH_TIMEOUT_DEFAULT=60
readonly POLL_INTERVAL=2
readonly CURL_MAX_TIME=30

log() { printf '[rauthy-bootstrap] %s\n' "$*"; }
warn() { printf '[rauthy-bootstrap] WARNUNG: %s\n' "$*" >&2; }
die() {
  printf '[rauthy-bootstrap] FEHLER: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'USAGE'
Verwendung: scripts/rauthy-bootstrap.sh [--timeout SEKUNDEN] [--via-compose] [--help]

  --timeout SEKUNDEN  Wartezeit auf Rauthy-Health (Standard: 60).
  --via-compose       Das Skript in einem fluechtigen Container im Compose-Netz
                      ausfuehren (RAUTHY_INTERNAL_URL ist vom Host aus nicht
                      aufloesbar). Braucht podman-compose und den laufenden
                      Stack.
  --help              Diese Hilfe anzeigen.

Das Skript liest seine Werte aus config/local-secrets.conf (siehe
config/env-template). Es legt fehlende Rollen, Nutzer und OIDC-Clients an
und aktualisiert vorhandene OIDC-Clients samt Client-Secret.
USAGE
}

health_timeout="${HEALTH_TIMEOUT_DEFAULT}"
via_compose=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --timeout)
      [[ $# -ge 2 ]] || die "--timeout erwartet einen Wert."
      health_timeout="$2"
      shift
      ;;
    --via-compose)
      via_compose=true
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      die "Unbekannte Option: $1 (--help zeigt die Verwendung)."
      ;;
  esac
  shift
done

if [[ ! "${health_timeout}" =~ ^[0-9]+$ ]] || ((health_timeout < 1)); then
  die "--timeout muss eine positive Ganzzahl sein: ${health_timeout}"
fi

[[ -f "${SECRETS_FILE}" ]] \
  || die "${SECRETS_FILE} fehlt; Werte aus config/env-template ableiten."
if grep -q '<' "${SECRETS_FILE}"; then
  die "${SECRETS_FILE} enthaelt noch Platzhalter aus config/env-template."
fi

set -a
# shellcheck source=/dev/null
source "${SECRETS_FILE}"
set +a

# Einmalige Migration der Collector-Credential-Namen aus M11-Vorversionen.
if [[ -z "${OIDC_COLLECTOR_CLIENT_ID:-}" && -n "${OIDC_CLIENT_ID_COLLECTOR:-}" ]]; then
  printf '[rauthy-bootstrap] WARNUNG: OIDC_CLIENT_ID_COLLECTOR ist veraltet; nutze OIDC_COLLECTOR_CLIENT_ID.\n' >&2
  OIDC_COLLECTOR_CLIENT_ID="${OIDC_CLIENT_ID_COLLECTOR}"
fi
if [[ -z "${OIDC_COLLECTOR_CLIENT_SECRET:-}" && -n "${OIDC_CLIENT_SECRET_COLLECTOR:-}" ]]; then
  printf '[rauthy-bootstrap] WARNUNG: OIDC_CLIENT_SECRET_COLLECTOR ist veraltet; nutze OIDC_COLLECTOR_CLIENT_SECRET.\n' >&2
  OIDC_COLLECTOR_CLIENT_SECRET="${OIDC_CLIENT_SECRET_COLLECTOR}"
fi

# RAUTHY_INTERNAL_URL ist nur im Compose-Netz aufloesbar. --via-compose startet
# dieses Skript in einem fluechtigen step-ca-Container (bash, curl, jq) im
# auth_net; das Repo wird als read-only Kopie in ein temporaeres Verzeichnis
# gemountet, damit kein Host-Pfad umgelabelt wird. Das innere Skript liest die
# Secrets aus der Kopie, nicht aus der Prozessliste.
BOOTSTRAP_TMPDIR=""
cleanup_bootstrap_tmpdir() {
  if [[ -n "${BOOTSTRAP_TMPDIR}" ]]; then
    rm -rf "${BOOTSTRAP_TMPDIR}"
  fi
}

run_via_compose() {
  command -v podman-compose >/dev/null 2>&1 \
    || die "podman-compose fehlt fuer --via-compose."
  [[ -f "${GIT_ROOT}/podman-compose.yml" ]] \
    || die "${GIT_ROOT}/podman-compose.yml fehlt."

  # podman-compose interpoliert die ganze Compose-Datei, auch den nicht
  # gestarteten rauthy-Service. Die beiden Werte werden deshalb wie in
  # stack-up.sh aus dem Token abgeleitet (hier ohne Zugriffsliste, weil sie
  # im step-ca-Container ungenutzt sind).
  local name="${RAUTHY_BOOTSTRAP_API_KEY%%\$*}"
  local secret="${RAUTHY_BOOTSTRAP_API_KEY#*\$}"
  : "${BOOTSTRAP_API_KEY:=$(printf '%s' '{"name":"'"${name}"'","exp":null,"access":[]}' | base64 | tr -d '\n')}"
  : "${BOOTSTRAP_API_KEY_SECRET:=${secret}}"
  export BOOTSTRAP_API_KEY BOOTSTRAP_API_KEY_SECRET

  BOOTSTRAP_TMPDIR="$(mktemp -d "${TMPDIR:-/tmp}/rauthy-bootstrap.XXXXXX")"
  trap cleanup_bootstrap_tmpdir EXIT
  mkdir -p "${BOOTSTRAP_TMPDIR}/scripts" "${BOOTSTRAP_TMPDIR}/config"
  cp "${SCRIPT_DIR}/rauthy-bootstrap.sh" "${BOOTSTRAP_TMPDIR}/scripts/"
  cp "${SECRETS_FILE}" "${BOOTSTRAP_TMPDIR}/config/local-secrets.conf"
  chmod 600 "${BOOTSTRAP_TMPDIR}/config/local-secrets.conf"

  log "Starte Bootstrap im Compose-Netz (step-ca-Container)."
  # -u 0:0: Im rootless Podman ist Container-root der Host-Nutzer; nur so kann
  # der fluechtige Mount (mktemp, Modus 0700) gelesen werden.
  podman-compose -f "${GIT_ROOT}/podman-compose.yml" -p verteilter-taschenrechner \
    run --rm -T --no-deps -u 0:0 --entrypoint bash \
    -e GIT_ROOT="${BOOTSTRAP_TMPDIR}" \
    -e OIDC_CA_CERT_PATH="${OIDC_CA_CERT_PATH:-/step-ca-root/ca.crt}" \
    -v "${BOOTSTRAP_TMPDIR}:${BOOTSTRAP_TMPDIR}:ro,Z" \
    step-ca "${BOOTSTRAP_TMPDIR}/scripts/rauthy-bootstrap.sh" --timeout "${health_timeout}"
}

if [[ "${via_compose}" == true ]]; then
  run_via_compose
  exit 0
fi

require_env() {
  local name
  for name in "$@"; do
    [[ -n "${!name:-}" ]] || die "Umgebungsvariable ${name} ist nicht gesetzt."
  done
}

require_env \
  RAUTHY_INTERNAL_URL \
  RAUTHY_BOOTSTRAP_API_KEY \
  RAUTHY_ADMIN_EMAIL \
  RAUTHY_ADMIN_PASSWORD \
  RAUTHY_USER1_EMAIL \
  RAUTHY_USER1_PASSWORD \
  RAUTHY_USER2_EMAIL \
  RAUTHY_USER2_PASSWORD \
  WEBUI_PORT \
  OIDC_CLIENT_ID_BFF \
  OIDC_CLIENT_SECRET_BFF \
  OIDC_CLIENT_ID_BACKEND \
  OIDC_CLIENT_SECRET_BACKEND \
  OIDC_CLIENT_ID_OPERATOR \
  OIDC_CLIENT_SECRET_OPERATOR \
  OIDC_COLLECTOR_CLIENT_ID \
  OIDC_COLLECTOR_CLIENT_SECRET \
  OIDC_AUDIENCE_BACKEND \
  OIDC_AUDIENCE_COLLECTOR \
  OIDC_AUDIENCE_FRONTEND

# Rauthy akzeptiert ein extern gesetztes Client-Secret nur mit genau
# SECRET_LEN_CLIENTS (64) Zeichen. Eine kuerzere oder leere Angabe wuerde sonst
# erst als HTTP 400 der Admin-API auffallen; hier wird sie vorher benannt.
require_client_secret() {
  local name="$1"
  local value="${!name:-}"
  if ((${#value} != 64)); then
    die "${name} muss genau 64 Zeichen haben (Rauthy SECRET_LEN_CLIENTS), hat aber ${#value}."
  fi
}

require_client_secret OIDC_CLIENT_SECRET_BFF
require_client_secret OIDC_CLIENT_SECRET_BACKEND
require_client_secret OIDC_CLIENT_SECRET_OPERATOR
require_client_secret "OIDC_COLLECTOR_CLIENT_SECRET"

# RAUTHY_INTERNAL_URL ist die Basis ohne /auth/v1 (z. B. https://rauthy:8443).
case "${RAUTHY_INTERNAL_URL}" in
  */auth/v1 | */auth/v1/)
    die "RAUTHY_INTERNAL_URL muss die Basis ohne /auth/v1 sein."
    ;;
esac
readonly API_BASE="${RAUTHY_INTERNAL_URL%/}/auth/v1"
readonly PUBLIC_ORIGIN="https://localhost:${WEBUI_PORT}"

# Explizite CA-Pruefung, wenn der Aufrufer das step-ca-Root bereitstellt
# (--via-compose setzt OIDC_CA_CERT_PATH). Sonst gilt der System-Truststore
# beziehungsweise CURL_CA_BUNDLE/SSL_CERT_FILE.
CURL_TLS_ARGS=()
if [[ -n "${OIDC_CA_CERT_PATH:-}" ]]; then
  CURL_TLS_ARGS=(--cacert "${OIDC_CA_CERT_PATH}")
fi

wait_for_rauthy() {
  local url="${API_BASE}/.well-known/openid-configuration"
  local deadline=$((SECONDS + health_timeout))
  log "Warte auf Rauthy (${url}, max. ${health_timeout}s)."
  while ((SECONDS < deadline)); do
    if curl --silent --show-error --fail --max-time 5 \
      "${CURL_TLS_ARGS[@]}" \
      --output /dev/null "${url}" 2>/dev/null; then
      log "Rauthy ist erreichbar."
      return 0
    fi
    sleep "${POLL_INTERVAL}"
  done
  die "Rauthy ist nach ${health_timeout}s nicht erreichbar (${url})."
}

api_request() {
  local method="$1"
  local path="$2"
  local body="${3-}"
  local -a args=(
    --silent --show-error --max-time "${CURL_MAX_TIME}"
    "${CURL_TLS_ARGS[@]}"
    --request "${method}"
    --header "Authorization: API-Key ${RAUTHY_BOOTSTRAP_API_KEY}"
    --header 'Accept: application/json'
    --write-out '\n%{http_code}'
    --url "${API_BASE}${path}"
  )
  if [[ -n "${body}" ]]; then
    args+=(--header 'Content-Type: application/json' --data "${body}")
  fi

  local response status payload
  response="$(curl "${args[@]}")" \
    || die "Rauthy-Admin-API nicht erreichbar: ${method} ${path}"
  status="${response##*$'\n'}"
  payload="${response%$'\n'*}"
  if [[ "${status}" != 2* ]]; then
    die "Rauthy-Admin-API ${method} ${path}: HTTP ${status}: ${payload}"
  fi
  printf '%s' "${payload}"
}

ensure_role() {
  local name="$1"
  local roles
  roles="$(api_request GET /roles)"
  if jq -e --arg n "${name}" 'any(.[]; .name == $n)' <<<"${roles}" >/dev/null; then
    log "Rolle '${name}' vorhanden."
    return 0
  fi
  api_request POST /roles "$(jq -nc --arg n "${name}" '{role: $n}')" >/dev/null
  log "Rolle '${name}' angelegt."
}

ensure_user() {
  local email="$1"
  local given_name="$2"
  local family_name="$3"
  local role="$4"
  local users
  users="$(api_request GET /users)"
  if jq -e --arg e "${email}" \
    'any(.[]; ((.email // "") | ascii_downcase) == ($e | ascii_downcase))' \
    <<<"${users}" >/dev/null; then
    log "Nutzer '${email}' vorhanden."
    return 0
  fi
  local body
  body="$(jq -nc \
    --arg email "${email}" \
    --arg given "${given_name}" \
    --arg family "${family_name}" \
    --arg role "${role}" \
    '{email: $email, given_name: $given, family_name: $family,
      language: "de", roles: [$role]}')"
  api_request POST /users "${body}" >/dev/null
  log "Nutzer '${email}' mit Rolle '${role}' angelegt."
}

user_id_by_email() {
  local email="$1" users id
  users="$(api_request GET /users)"
  id="$(jq -r --arg e "${email}" \
    'first(.[] | select(((.email // "") | ascii_downcase) == ($e | ascii_downcase)) | .id) // empty' \
    <<<"${users}")"
  [[ -n "${id}" ]] || die "Nutzer '${email}' wurde nicht gefunden."
  printf '%s' "${id}"
}

# Setzt das Passwort idempotent ueber die Admin-API. Der Endpoint ist
# PUT/PATCH /users/{id} mit einer Patch-Operation (Rauthy: "Modifies a user via
# a patch operation"); PATCH ist die vom Admin-UI genutzte Methode.
ensure_user_password() {
  local email="$1"
  local password="$2"
  local uid output
  uid="$(user_id_by_email "${email}")"
  # Rauthy verweigert die Wiederverwendung der letzten drei Passwoerter. Das
  # ist beim zweiten Bootstrap der Normalfall und kein Fehler: der Wert ist
  # bereits gesetzt. Andere Fehler werden unveraendert gemeldet.
  if ! output="$(api_request PATCH "/users/${uid}" \
    "$(jq -nc --arg p "${password}" '{put: [{key: "password", value: $p}], del: []}')" 2>&1)"; then
    if [[ "${output}" == *'must not be one of the last 3 used passwords'* ]]; then
      log "Passwort fuer '${email}' ist bereits gesetzt (Rauthy verweigert Wiederverwendung)."
      return 0
    fi
    printf '%s\n' "${output}" >&2
    exit 1
  fi
  log "Passwort fuer '${email}' gesetzt."
}

ensure_client() {
  local id="$1"
  local body="$2"
  local secret="$3"
  local clients
  clients="$(api_request GET /clients)"
  if ! jq -e --arg id "${id}" 'any(.[]; .id == $id)' <<<"${clients}" >/dev/null; then
    # NewClientRequest kennt nur wenige Felder; flows, Audience und Scopes
    # werden von Rauthy erst beim Update uebernommen.
    api_request POST /clients "${body}" >/dev/null
    log "OIDC-Client '${id}' angelegt."
  fi
  # PUT /clients/{id} setzt die Konfiguration, aber nicht das Secret.
  # UpdateClientRequest kennt die id nicht als Body-Feld; sie steht im Pfad.
  api_request PUT "/clients/${id}" "$(jq -c 'del(.id)' <<<"${body}")" >/dev/null
  # PUT /clients/{id}/secret uebernimmt ein vorgegebenes Secret statt ein
  # zufaelliges zu erzeugen. Ohne diesen Schritt wichen Stack und Rauthy ab,
  # und client_credentials endete mit HTTP 401 (Invalid 'client_secret').
  api_request PUT "/clients/${id}/secret" \
    "$(jq -nc --arg s "${secret}" '{secret: $s, cache_current_hours: null}')" >/dev/null
  log "OIDC-Client '${id}' aktualisiert (Konfiguration und Secret)."
}

# Gemeinsame Client-Felder. Das Secret kommt aus config/local-secrets.conf,
# damit Stack und Rauthy denselben Wert nutzen; Rauthy erzeugt nur dann ein
# eigenes, wenn keins uebergeben wird.
client_common() {
  local secret="$1"
  jq -nc \
    --arg alg 'RS256' \
    --argjson lifetime 3600 \
    --argjson code_lifetime 60 \
    --arg secret "${secret}" \
    '{enabled: true, confidential: true,
      access_token_alg: $alg, id_token_alg: $alg,
      access_token_lifetime: $lifetime,
      auth_code_lifetime: $code_lifetime,
      secret: $secret,
      force_mfa: false, claims_at_root: false,
      actor_same_client: false}'
}

wait_for_rauthy

ensure_role admin
ensure_role user

ensure_user "${RAUTHY_ADMIN_EMAIL}" admin Admin admin
ensure_user "${RAUTHY_USER1_EMAIL}" user1 User user
ensure_user "${RAUTHY_USER2_EMAIL}" user2 User user
ensure_user_password "${RAUTHY_ADMIN_EMAIL}" "${RAUTHY_ADMIN_PASSWORD}"
ensure_user_password "${RAUTHY_USER1_EMAIL}" "${RAUTHY_USER1_PASSWORD}"
ensure_user_password "${RAUTHY_USER2_EMAIL}" "${RAUTHY_USER2_PASSWORD}"

# Browser/BFF: Authorization Code + PKCE, Token-Exchange fuer Backend und
# Collector-Abruf. Die Audience-Namen stammen aus OIDC_AUDIENCE_*.
bff_body="$(client_common "${OIDC_CLIENT_SECRET_BFF}" | jq -c \
  --arg id "${OIDC_CLIENT_ID_BFF}" \
  --arg redirect "${PUBLIC_ORIGIN}/login/oauth2/code/rauthy" \
  --arg logout "${PUBLIC_ORIGIN}/" \
  --arg origin "${PUBLIC_ORIGIN}" \
  --arg aud_frontend "${OIDC_AUDIENCE_FRONTEND}" \
  --arg aud_backend "${OIDC_AUDIENCE_BACKEND}" \
  --arg aud_collector "${OIDC_AUDIENCE_COLLECTOR}" \
  '. + {
    id: $id, name: "Browser BFF",
    redirect_uris: [$redirect],
    post_logout_redirect_uris: [$logout],
    allowed_origins: [$origin],
    flows_enabled: [
      "authorization_code", "refresh_token",
      "urn:ietf:params:oauth:grant-type:token-exchange"
    ],
    auth_code_lifetime: 300,
    scopes: ["openid", "profile"],
    default_scopes: ["openid", "profile"],
    challenges: ["S256"],
    allowed_resources: [$aud_frontend, $aud_backend, $aud_collector]
  }')"

# Backend: client_credentials mit der eigenen Audience.
backend_body="$(client_common "${OIDC_CLIENT_SECRET_BACKEND}" | jq -c \
  --arg id "${OIDC_CLIENT_ID_BACKEND}" \
  --arg aud "${OIDC_AUDIENCE_BACKEND}" \
  '. + {
    id: $id, name: "Backend",
    redirect_uris: [],
    flows_enabled: ["client_credentials"],
    scopes: ["openid"], default_scopes: ["openid"],
    allowed_resources: [$aud]
  }')"

# Operator: Betriebsaufrufe; eine Audience ist in den Quellen nicht benannt
# (docs/fine-concept-auth.md Abschnitt 8.2, offen). Deshalb keine erfundene
# Audience, sondern nur der Client mit client_credentials.
operator_body="$(client_common "${OIDC_CLIENT_SECRET_OPERATOR}" | jq -c \
  --arg id "${OIDC_CLIENT_ID_OPERATOR}" \
  '. + {
    id: $id, name: "Operator",
    redirect_uris: [],
    flows_enabled: ["client_credentials"],
    scopes: ["openid"], default_scopes: ["openid"]
  }')"

# Collector: client_credentials mit Audience otlp-collector. default_aud
# setzt die Audience auch dann, wenn der Aufrufer den Parameter `audience`
# statt des RFC-8707-Parameters `resource` sendet; Rauthy wertet `audience`
# nicht aus, der Collector prueft aber die Audience.
collector_body="$(client_common "${OIDC_COLLECTOR_CLIENT_SECRET}" | jq -c \
  --arg id "${OIDC_COLLECTOR_CLIENT_ID}" \
  --arg aud "${OIDC_AUDIENCE_COLLECTOR}" \
  '. + {
    id: $id, name: "OTLP-Collector",
    redirect_uris: [],
    flows_enabled: ["client_credentials"],
    scopes: ["openid"], default_scopes: ["openid"],
    allowed_resources: [$aud],
    default_aud: [$aud]
  }')"

ensure_client "${OIDC_CLIENT_ID_BFF}" "${bff_body}" "${OIDC_CLIENT_SECRET_BFF}"
ensure_client "${OIDC_CLIENT_ID_BACKEND}" "${backend_body}" "${OIDC_CLIENT_SECRET_BACKEND}"
ensure_client "${OIDC_CLIENT_ID_OPERATOR}" "${operator_body}" "${OIDC_CLIENT_SECRET_OPERATOR}"
ensure_client "${OIDC_COLLECTOR_CLIENT_ID}" "${collector_body}" "${OIDC_COLLECTOR_CLIENT_SECRET}"

log "Client-Secrets wurden aus config/local-secrets.conf gesetzt."
warn "Nutzer-Passwoerter legt Rauthy selbst fest beziehungsweise sie sind in
den Quellen offen (docs/fine-concept-auth.md Abschnitt 3.2); sie werden nicht
von diesem Skript gesetzt."

log "Bootstrap abgeschlossen."
