#!/usr/bin/env bash
# Linting: shellcheck scripts/rauthy-bootstrap.sh
# Testing: scripts/rauthy-bootstrap.sh --help
# Frameworks: shellcheck, curl, jq
#
# Idempotentes Rauthy-Bootstrap ueber die Admin-API: Rollen `admin` und `user`,
# die Nutzer `admin` (Rolle admin), `user1` und `user2` (Rolle user) sowie die
# OIDC-Clients Browser/BFF, Backend, Operator und Collector. Vorhandene Objekte
# werden per GET erkannt und nicht erneut angelegt; sie werden auch nicht
# stillschweigend ueberschrieben.
#
# Authentifizierung: API-Key im Header `Authorization: API-Key <secret>`.
# Der Key braucht Lesen/Anlegen fuer Rollen, Nutzer und Clients. Der Key und
# alle uebrigen Werte kommen ausschliesslich aus der Umgebung beziehungsweise
# config/local-secrets.conf, nie aus diesem Skript.
#
# TLS: die interne Rauthy-Strecke nutzt ein step-ca-Zertifikat. Die CA-Root
# wird ueber den System-Truststore oder CURL_CA_BUNDLE/SSL_CERT_FILE vertraut;
# dieses Skript verwendet bewusst kein `curl -k`.
#
# Vor dem ersten API-Aufruf wartet das Skript auf den OIDC-Discovery-Endpunkt
# von Rauthy. Ein Timeout oder eine Fehlerantwort der API beendet es mit
# Exit-Code 1 und einer Meldung auf stderr. Das Skript muss dort laufen, wo
# RAUTHY_INTERNAL_URL aufloesbar ist (Compose-Netz oder podman exec).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GIT_ROOT="$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel)"
readonly SCRIPT_DIR GIT_ROOT
readonly SECRETS_FILE="${GIT_ROOT}/config/local-secrets.conf"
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
Verwendung: scripts/rauthy-bootstrap.sh [--timeout SEKUNDEN] [--help]

  --timeout SEKUNDEN  Wartezeit auf Rauthy-Health (Standard: 60).
  --help              Diese Hilfe anzeigen.

Das Skript liest seine Werte aus config/local-secrets.conf (siehe
config/env-template). Es legt fehlende Rollen, Nutzer und OIDC-Clients an
und laesst vorhandene Objekte unveraendert.
USAGE
}

health_timeout="${HEALTH_TIMEOUT_DEFAULT}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --timeout)
      [[ $# -ge 2 ]] || die "--timeout erwartet einen Wert."
      health_timeout="$2"
      shift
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
  RAUTHY_USER1_EMAIL \
  RAUTHY_USER2_EMAIL \
  OIDC_CLIENT_ID_BFF \
  OIDC_CLIENT_ID_BACKEND \
  OIDC_CLIENT_ID_OPERATOR \
  OIDC_COLLECTOR_CLIENT_ID \
  OIDC_AUDIENCE_BACKEND \
  OIDC_AUDIENCE_COLLECTOR

# RAUTHY_INTERNAL_URL ist die Basis ohne /auth/v1 (z. B. https://rauthy:8443).
case "${RAUTHY_INTERNAL_URL}" in
  */auth/v1 | */auth/v1/)
    die "RAUTHY_INTERNAL_URL muss die Basis ohne /auth/v1 sein."
    ;;
esac
readonly API_BASE="${RAUTHY_INTERNAL_URL%/}/auth/v1"
readonly PUBLIC_ORIGIN="https://localhost:${WEBUI_PORT:-8443}"

wait_for_rauthy() {
  local url="${API_BASE}/.well-known/openid-configuration"
  local deadline=$((SECONDS + health_timeout))
  log "Warte auf Rauthy (${url}, max. ${health_timeout}s)."
  while ((SECONDS < deadline)); do
    if curl --silent --show-error --fail --max-time 5 \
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

ensure_client() {
  local id="$1"
  local body="$2"
  local clients
  clients="$(api_request GET /clients)"
  if jq -e --arg id "${id}" 'any(.[]; .id == $id)' <<<"${clients}" >/dev/null; then
    log "OIDC-Client '${id}' vorhanden."
    return 0
  fi
  api_request POST /clients "${body}" >/dev/null
  log "OIDC-Client '${id}' angelegt."
}

# Gemeinsame Client-Felder; Rauthy erzeugt das Client-Secret selbst.
client_common() {
  jq -nc \
    --arg alg 'RS256' \
    --argjson lifetime 3600 \
    '{enabled: true, confidential: true,
      access_token_alg: $alg, id_token_alg: $alg,
      access_token_lifetime: $lifetime,
      force_mfa: false, claims_at_root: false,
      actor_same_client: false}'
}

wait_for_rauthy

ensure_role admin
ensure_role user

ensure_user "${RAUTHY_ADMIN_EMAIL}" admin Admin admin
ensure_user "${RAUTHY_USER1_EMAIL}" user1 User user
ensure_user "${RAUTHY_USER2_EMAIL}" user2 User user

# Browser/BFF: Authorization Code + PKCE, Token-Exchange fuer Backend und
# Collector-Abruf. Die Audience-Namen stammen aus OIDC_AUDIENCE_*.
bff_body="$(client_common | jq -c \
  --arg id "${OIDC_CLIENT_ID_BFF}" \
  --arg redirect "${PUBLIC_ORIGIN}/login/oauth2/code/rauthy" \
  --arg logout "${PUBLIC_ORIGIN}/" \
  --arg origin "${PUBLIC_ORIGIN}" \
  --arg aud_backend "${OIDC_AUDIENCE_BACKEND}" \
  --arg aud_collector "${OIDC_AUDIENCE_COLLECTOR}" \
  '. + {
    id: $id, name: "Browser/BFF",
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
    allowed_resources: [$aud_backend, $aud_collector]
  }')"

# Backend: client_credentials mit der eigenen Audience.
backend_body="$(client_common | jq -c \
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
operator_body="$(client_common | jq -c \
  --arg id "${OIDC_CLIENT_ID_OPERATOR}" \
  '. + {
    id: $id, name: "Operator",
    redirect_uris: [],
    flows_enabled: ["client_credentials"],
    scopes: ["openid"], default_scopes: ["openid"]
  }')"

# Collector: client_credentials mit Audience otlp-collector.
collector_body="$(client_common | jq -c \
  --arg id "${OIDC_COLLECTOR_CLIENT_ID}" \
  --arg aud "${OIDC_AUDIENCE_COLLECTOR}" \
  '. + {
    id: $id, name: "OTLP-Collector",
    redirect_uris: [],
    flows_enabled: ["client_credentials"],
    scopes: ["openid"], default_scopes: ["openid"],
    allowed_resources: [$aud]
  }')"

ensure_client "${OIDC_CLIENT_ID_BFF}" "${bff_body}"
ensure_client "${OIDC_CLIENT_ID_BACKEND}" "${backend_body}"
ensure_client "${OIDC_CLIENT_ID_OPERATOR}" "${operator_body}"
ensure_client "${OIDC_COLLECTOR_CLIENT_ID}" "${collector_body}"

warn "Client-Secrets und Nutzer-Passwoerter legt Rauthy selbst fest beziehungsweise
sie sind in den Quellen offen (docs/fine-concept-auth.md Abschnitt 3.2); sie
werden nicht von diesem Skript gesetzt."

log "Bootstrap abgeschlossen."
