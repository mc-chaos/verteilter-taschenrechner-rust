#!/usr/bin/env bash
# Linting: shellcheck scripts/stack-up.sh
# Testing: scripts/stack-up.sh --help
# Frameworks: shellcheck, podman-compose
#
# Startet den kompletten Podman-Compose-Stack. Ohne gueltige lokale
# Konfiguration bricht das Skript fail-fast ab; mit --init-local-secrets werden
# zufaellige lokale Passwoerter unter config/local-secrets.conf (chmod 600)
# erzeugt. Anschliessend wird bis zu 90 Sekunden auf /api/health ueber HTTPS
# (mit der step-ca-Root) gewartet.
#
# Mit --bootstrap wird nach dem Rauthy-Start zusaetzlich
# scripts/rauthy-bootstrap.sh --via-compose ausgefuehrt (Rollen, Nutzer,
# OIDC-Clients). Eine frische Datenbank (CI mit --init-local-secrets, ohne
# ADMIN_SUB in der Secrets-Datei) hat diese Objekte noch nicht; der Bootstrap
# muss deshalb vor der Admin-Sub-Ermittlung und vor den Migrationen laufen.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GIT_ROOT="$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel)"
COMMON_DIR="$(git -C "${GIT_ROOT}" rev-parse --git-common-dir)"
case "${COMMON_DIR}" in
  /*) ;;
  *) COMMON_DIR="${GIT_ROOT}/${COMMON_DIR}" ;;
esac
MAIN_ROOT="$(cd "${COMMON_DIR}/.." && pwd -P)"
readonly SCRIPT_DIR GIT_ROOT MAIN_ROOT
readonly COMPOSE_FILE="${GIT_ROOT}/podman-compose.yml"
# Die lokalen Secrets gehoeren zum Projekt, nicht zum Worktree: Ein Worktree
# hat keine eigene config/local-secrets.conf, und ein temporaerer Symlink
# waere nicht dauerhaft. MAIN_ROOT ist die Git-Wurzel des gemeinsamen
# Repositories (im Haupt-Checkout identisch mit GIT_ROOT).
readonly SECRETS_FILE="${MAIN_ROOT}/config/local-secrets.conf"
readonly OTEL_CONFIG_FILE="${GIT_ROOT}/services/otel/otel-collector-config.yaml"
readonly PROJECT_NAME="verteilter-taschenrechner"
readonly HEALTH_TIMEOUT_DEFAULT=90
# Wartezeit fuer den Datenbankstart vor dem idempotenten Init-Nachlauf; vom
# --timeout der Health-Pruefung unabhaengig.
readonly DB_READY_TIMEOUT=60

# Der Haupt-Checkout-Pfad ist kurz genug fuer AF_UNIX-Sockets; alle
# Build-/Test-Artefakte bleiben zu 100 % unter der Projekt-Git-Wurzel.
export TMPDIR="${MAIN_ROOT}/tmp"
mkdir -p "${TMPDIR}"

# Rootless Podman (pasta): mappt host.containers.internal auf das Host-Loopback,
# damit der optionale otel-mcp-Debug-Exporter strikt an Loopback gebunden
# bleiben kann (kein 0.0.0.0 noetig). Die Option wird nur gesetzt, wenn der
# Debug-Exporter tatsaechlich aktiv ist; sonst erhalten auch frontend/webui
# keine Loopback-Reichweite des Hosts.
otel_debug_enabled() {
  grep -Eq '^[[:space:]]*- otlphttp/otel_mcp' "${OTEL_CONFIG_FILE}"
}

if otel_debug_enabled; then
  PASTA_CONF="${TMPDIR}/containers-pasta.conf"
  PASTA_GW_PREFIX="169.254"
  printf '[network]\npasta_options = ["--map-host-loopback", "%s.1.2"]\n' "${PASTA_GW_PREFIX}" >"${PASTA_CONF}"
  export CONTAINERS_CONF_OVERRIDE="${PASTA_CONF}"
  printf 'Debug-Exporter aktiv: --map-host-loopback gesetzt.\n'
else
  printf 'Debug-Exporter inaktiv: keine Pasta-Loopback-Option gesetzt.\n'
fi

init_secrets=false
bootstrap=false
health_timeout="${HEALTH_TIMEOUT_DEFAULT}"

usage() {
  cat <<'USAGE'
Verwendung: scripts/stack-up.sh [--init-local-secrets] [--bootstrap] [--timeout SEKUNDEN]

  --init-local-secrets  Erzeugt fehlende lokale Secrets mit Zufallswerten.
  --bootstrap           Fuehrt nach dem Rauthy-Start scripts/rauthy-bootstrap.sh
                        --via-compose aus (Rollen, Nutzer, OIDC-Clients).
  --timeout SEKUNDEN    Wartezeit auf /api/health (Standard: 90).
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --init-local-secrets)
      init_secrets=true
      ;;
    --bootstrap)
      bootstrap=true
      ;;
    --timeout)
      if [[ $# -lt 2 ]]; then
        printf 'FEHLER: --timeout erwartet einen Wert.\n' >&2
        exit 2
      fi
      health_timeout="$2"
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      printf 'FEHLER: Unbekannte Option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
  shift
done

if [[ ! "${health_timeout}" =~ ^[0-9]+$ ]] || ((health_timeout < 1)); then
  printf 'FEHLER: --timeout muss eine positive Ganzzahl sein: %s\n' \
    "${health_timeout}" >&2
  exit 2
fi

random_hex() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -hex 16
  else
    od -An -N16 -tx1 /dev/urandom | tr -d ' \n'
  fi
}

# 64 Hex-Zeichen: Rauthy 0.38.3 verlangt fuer BOOTSTRAP_API_KEY_SECRET
# mindestens API_KEY_LENGTH (64) Zeichen und bricht sonst beim Start ab.
random_secret_64() {
  printf '%s%s' "$(random_hex)" "$(random_hex)"
}

# Passwort, das Rauthys Standard-Policy erfuellt (Gross-/Kleinbuchstabe,
# Ziffer, Sonderzeichen). random_hex allein ist nur lowercase.
random_password() {
  printf '%sAa1!' "$(random_hex)"
}

# 32 zufaellige Bytes als Base64: genau das Format, das Rauthy fuer einen
# ENC_KEYS-Schluessel erwartet ("An encryption key must be exactly 32 bytes
# long"). random_hex liefert 16 Byte und ist dafuer zu kurz.
random_base64_32() {
  local key
  if command -v openssl >/dev/null 2>&1; then
    key="$(openssl rand -base64 32 | tr -d '\n')"
  else
    key="$(head -c 32 /dev/urandom | base64 | tr -d '\n')"
  fi
  # Kein stiller Fallback: Ein falsch erzeugter Schluessel faellt hier auf,
  # statt Rauthy spaeter in einen Crash-Loop zu schicken.
  if [[ ! "${key}" =~ ^[A-Za-z0-9+/]{43}=$ ]]; then
    printf 'FEHLER: Erzeugter ENC_KEYS-Schluessel ist kein 32-Byte-Base64.\n' >&2
    return 1
  fi
  printf '%s' "${key}"
}

# Prueft ENC_KEYS/ENC_KEY_ACTIVE gegen das Format von Rauthy 0.38.3:
# mindestens ein Eintrag "<key_id>/<32-Byte-Schluessel als Standard-Base64>",
# mehrere durch Leerraum getrennt (Rauthy: 'Format: "<id>/<key> <id>/<key>"'),
# jede key_id aus ^[a-zA-Z0-9:_-]{2,20}$, ENC_KEY_ACTIVE ist eine dieser ids.
# Gibt keine Werte aus.
enc_keyring_valid() {
  local keys="${1:-}" active="${2:-}" entry id key
  local -a entries=()
  local active_found=false
  [[ -n "${keys}" && -n "${active}" ]] || return 1
  [[ "${active}" =~ ^[A-Za-z0-9:_-]{2,20}$ ]] || return 1
  read -r -a entries <<<"${keys}"
  ((${#entries[@]} >= 1)) || return 1
  for entry in "${entries[@]}"; do
    [[ "${entry}" == */* ]] || return 1
    id="${entry%%/*}"
    key="${entry#*/}"
    [[ "${id}" =~ ^[A-Za-z0-9:_-]{2,20}$ ]] || return 1
    # 32 Byte Standard-Base64 sind immer 44 Zeichen mit genau einem '='.
    [[ "${key}" =~ ^[A-Za-z0-9+/]{43}=$ ]] || return 1
    [[ "${id}" == "${active}" ]] && active_found=true
  done
  [[ "${active_found}" == true ]]
}

resolve_loopback() {
  local resolved=""
  if command -v getent >/dev/null 2>&1; then
    resolved="$(getent ahostsv4 localhost | awk 'NR==1{print $1}')"
  fi
  if [[ -z "${resolved}" ]]; then
    resolved="127.0.0.1"
  fi
  printf '%s' "${resolved}"
}

init_local_secrets() {
  umask 077
  local loopback
  loopback="$(resolve_loopback)"
  # Port und Issuer gehoeren zusammen: Ein vor dem Aufruf exportierter Wert
  # (z. B. WEBUI_PORT=8141 fuer die Abnahme) gewinnt. Fehlt er, wird der Port
  # aus OIDC_ISSUER abgeleitet; ohne beides bricht das Skript ab, statt still
  # 8140 zu nehmen.
  local webui_port="${WEBUI_PORT:-}"
  if [[ -z "${webui_port}" && "${OIDC_ISSUER:-}" =~ ^https?://[^/]+:([0-9]+)(/|$) ]]; then
    webui_port="${BASH_REMATCH[1]}"
  fi
  if [[ -z "${webui_port}" ]]; then
    printf 'FEHLER: WEBUI_PORT fehlt und ist aus OIDC_ISSUER nicht ableitbar.\n' >&2
    printf '        Bitte WEBUI_PORT setzen (z. B. 8141).\n' >&2
    exit 1
  fi
  local oidc_issuer="${OIDC_ISSUER:-https://localhost:${webui_port}/auth/v1/}"
  local enc_key enc_key_id
  enc_key="$(random_base64_32)"
  enc_key_id="$(random_hex | cut -c1-16)"

  # Reihenfolge wie in config/env-template; alle dort gelisteten Schluessel.
  local -a secret_keys
  secret_keys=(
    LOOPBACK_BIND
    WEBUI_PORT
    POSTGRES_USER
    POSTGRES_PASSWORD
    POSTGRES_DB
    OTEL_MONITOR_USER
    OTEL_MONITOR_PASSWORD
    REDIS_PASSWORD
    REDIS_PASSWORD_FRONTEND
    REDIS_PASSWORD_BACKEND
    OIDC_ISSUER
    RAUTHY_PUB_URL
    RAUTHY_INTERNAL_URL
    ENC_KEYS
    ENC_KEY_ACTIVE
    HQL_SECRET_RAFT
    HQL_SECRET_API
    HQL_NODE_ID
    RP_ID
    RP_ORIGIN
    OIDC_AUDIENCE_FRONTEND
    OIDC_AUDIENCE_BACKEND
    OIDC_AUDIENCE_COLLECTOR
    OIDC_CLIENT_ID_BFF
    OIDC_CLIENT_SECRET_BFF
    OIDC_CLIENT_ID_BACKEND
    OIDC_CLIENT_SECRET_BACKEND
    OIDC_CLIENT_ID_OPERATOR
    OIDC_CLIENT_SECRET_OPERATOR
    OIDC_COLLECTOR_CLIENT_ID
    OIDC_COLLECTOR_CLIENT_SECRET # Collector-Client (aud=otlp-collector)
    SESSION_SECRET
    STEP_CA_NAME
    STEP_CA_URL
    STEP_CA_PROVISIONER
    STEP_CA_PASSWORD
    DB_MIGRATOR_USER
    DB_MIGRATOR_PASSWORD
    DB_FRONTEND_USER
    DB_FRONTEND_PASSWORD
    DB_BACKEND_USER
    DB_BACKEND_PASSWORD
    RAUTHY_ADMIN_USER
    RAUTHY_ADMIN_PASSWORD
    RAUTHY_DB_PASSWORD
    RAUTHY_BOOTSTRAP_API_KEY
    "RAUTHY_USER1_PASSWORD"
    "RAUTHY_USER2_PASSWORD"
    RAUTHY_ADMIN_EMAIL
    RAUTHY_USER1_EMAIL
    RAUTHY_USER2_EMAIL
  )

  declare -A secret_values
  secret_values[LOOPBACK_BIND]="${loopback}"
  secret_values[WEBUI_PORT]="${webui_port}"
  secret_values[POSTGRES_USER]="calculator"
  secret_values[POSTGRES_PASSWORD]="$(random_hex)"
  secret_values[POSTGRES_DB]="calculator"
  secret_values[OTEL_MONITOR_USER]="otel_monitor"
  secret_values[OTEL_MONITOR_PASSWORD]="$(random_hex)"
  secret_values[REDIS_PASSWORD]="$(random_hex)"
  secret_values[REDIS_PASSWORD_FRONTEND]="$(random_hex)"
  secret_values[REDIS_PASSWORD_BACKEND]="$(random_hex)"
  secret_values[OIDC_ISSUER]="${oidc_issuer}"
  # Rauthy 0.38 erwartet server.pub_url ohne Schema (host:port) und baut den
  # Issuer selbst; WEBUI_PORT bleibt der einzige Port, der sich aendert.
  secret_values[RAUTHY_PUB_URL]="${RAUTHY_PUB_URL:-localhost:${webui_port}}"
  secret_values[RAUTHY_INTERNAL_URL]="${RAUTHY_INTERNAL_URL:-https://rauthy:8443}"
  secret_values[ENC_KEYS]="${ENC_KEYS:-${enc_key_id}/${enc_key}}"
  secret_values[ENC_KEY_ACTIVE]="${ENC_KEY_ACTIVE:-${enc_key_id}}"
  secret_values[HQL_SECRET_RAFT]="${HQL_SECRET_RAFT:-$(random_hex)}"
  secret_values[HQL_SECRET_API]="${HQL_SECRET_API:-$(random_hex)}"
  secret_values[HQL_NODE_ID]="${HQL_NODE_ID:-1}"
  secret_values[RP_ID]="${RP_ID:-localhost}"
  secret_values[RP_ORIGIN]="${RP_ORIGIN:-https://localhost:${webui_port}}"
  secret_values[OIDC_AUDIENCE_FRONTEND]="frontend"
  secret_values[OIDC_AUDIENCE_BACKEND]="backend"
  secret_values[OIDC_AUDIENCE_COLLECTOR]="otlp-collector"
  secret_values[OIDC_CLIENT_ID_BFF]="bff"
  # 64 Zeichen: Rauthy akzeptiert ein extern gesetztes Client-Secret nur mit
  # SECRET_LEN_CLIENTS (scripts/rauthy-bootstrap.sh setzt es deklarativ).
  secret_values[OIDC_CLIENT_SECRET_BFF]="$(random_secret_64)"
  secret_values[OIDC_CLIENT_ID_BACKEND]="backend"
  secret_values[OIDC_CLIENT_SECRET_BACKEND]="$(random_secret_64)"
  secret_values[OIDC_CLIENT_ID_OPERATOR]="operator"
  secret_values[OIDC_CLIENT_SECRET_OPERATOR]="$(random_secret_64)"
  secret_values[OIDC_COLLECTOR_CLIENT_ID]="collector"
  secret_values[OIDC_COLLECTOR_CLIENT_SECRET]="$(random_secret_64)"
  secret_values[SESSION_SECRET]="$(random_hex)"
  secret_values[STEP_CA_NAME]="Rechner Dev CA"
  secret_values[STEP_CA_URL]="https://step-ca:9000"
  secret_values[STEP_CA_PROVISIONER]="rechner-jwk"
  # Ein Passwort fuer CA-Passwortdatei, JWK-Provisioner, Leaf-Ausstellung
  # und -Erneuerung. Kein zweiter Wert unter anderem Namen.
  secret_values[STEP_CA_PASSWORD]="$(random_hex)"
  secret_values[DB_MIGRATOR_USER]="migrator"
  secret_values[DB_MIGRATOR_PASSWORD]="$(random_hex)"
  secret_values[DB_FRONTEND_USER]="frontend_app"
  secret_values[DB_FRONTEND_PASSWORD]="$(random_hex)"
  secret_values[DB_BACKEND_USER]="backend_app"
  secret_values[DB_BACKEND_PASSWORD]="$(random_hex)"
  secret_values[RAUTHY_ADMIN_USER]="admin"
  secret_values[RAUTHY_ADMIN_PASSWORD]="$(random_password)"
  secret_values["RAUTHY_USER1_PASSWORD"]="$(random_password)"
  secret_values["RAUTHY_USER2_PASSWORD"]="$(random_password)"
  secret_values[RAUTHY_DB_PASSWORD]="$(random_hex)"
  # Der Admin-API-Key fuer scripts/rauthy-bootstrap.sh und die Admin-Sub-
  # Ermittlung in stack-up. Rauthy erwartet den Header
  # `Authorization: API-Key <name>$<secret>`; der Wert ist deshalb der
  # vollstaendige Token, nicht nur das Secret. Das Secret hat 64 Zeichen
  # (Rauthy-Mindestlaenge). ADMIN_SUB selbst wird bewusst nicht vorbelegt:
  # Er entsteht erst beim Rauthy-Bootstrap und wird zur Laufzeit ueber die
  # Admin-API gelesen (siehe admin_sub weiter unten).
  secret_values[RAUTHY_BOOTSTRAP_API_KEY]="${RAUTHY_BOOTSTRAP_API_KEY:-bootstrap\$$(random_secret_64)}"
  secret_values[RAUTHY_ADMIN_EMAIL]="${RAUTHY_ADMIN_EMAIL:-admin@localhost}"
  secret_values[RAUTHY_USER1_EMAIL]="${RAUTHY_USER1_EMAIL:-user1@localhost}"
  secret_values[RAUTHY_USER2_EMAIL]="${RAUTHY_USER2_EMAIL:-user2@localhost}"

  # %q quotet nur, wenn es noetig ist: Werte mit Leerzeichen oder
  # Sonderzeichen (z. B. STEP_CA_NAME="Rechner Dev CA") bleiben nach dem
  # `source` in stack-up, stack-down und run-e2e genau ein Wort.
  local key added=()
  if [[ -f "${SECRETS_FILE}" ]] && ! grep -q '<' "${SECRETS_FILE}"; then
    # Bestandsdatei: nur fehlende Schluessel ergaenzen. Vorhandene Werte -
    # auch ein exportierter Issuer oder Port - bleiben unangetastet.
    #
    # Ausnahme: Eine ungueltige ENC_KEYS/ENC_KEY_ACTIVE-Kombination laesst
    # Rauthy in einen Crash-Loop laufen. Sie wird hier erneuert, ohne einen
    # Wert auszugeben; die uebrigen Zeilen bleiben unveraendert.
    local -a existing_enc=()
    mapfile -d '' -t existing_enc < <(
      set +u
      # shellcheck source=/dev/null
      source "${SECRETS_FILE}" >/dev/null 2>&1
      printf '%s\0%s\0' "${ENC_KEYS:-}" "${ENC_KEY_ACTIVE:-}"
    )
    if [[ -n "${existing_enc[0]:-}${existing_enc[1]:-}" ]] &&
      ! enc_keyring_valid "${existing_enc[0]:-}" "${existing_enc[1]:-}"; then
      local enc_tmp="${SECRETS_FILE}.tmp.$$"
      printf 'WARNUNG: ENC_KEYS/ENC_KEY_ACTIVE in %s sind ungueltig; sie werden neu erzeugt.\n' \
        "${SECRETS_FILE}" >&2
      grep -vE '^ENC_(KEYS|KEY_ACTIVE)=' "${SECRETS_FILE}" >"${enc_tmp}" || true
      printf 'ENC_KEYS=%q\nENC_KEY_ACTIVE=%q\n' \
        "${enc_key_id}/${enc_key}" "${enc_key_id}" >>"${enc_tmp}"
      mv "${enc_tmp}" "${SECRETS_FILE}"
      chmod 600 "${SECRETS_FILE}"
    fi
    if [[ -s "${SECRETS_FILE}" ]] && [[ -n "$(tail -c1 "${SECRETS_FILE}")" ]]; then
      printf '\n' >>"${SECRETS_FILE}"
    fi
    for key in "${secret_keys[@]}"; do
      if ! grep -qE "^${key}=" "${SECRETS_FILE}"; then
        printf '%s=%q\n' "${key}" "${secret_values[${key}]}" >>"${SECRETS_FILE}"
        added+=("${key}")
      fi
    done
    if ((${#added[@]})); then
      chmod 600 "${SECRETS_FILE}"
      printf 'Lokale Konfiguration ergaenzt: %s\n' "${added[*]}"
    else
      printf 'Vorhandene lokale Konfiguration bleibt unveraendert: %s\n' "${SECRETS_FILE}"
    fi
    return 0
  fi
  for key in "${secret_keys[@]}"; do
    printf '%s=%q\n' "${key}" "${secret_values[${key}]}"
  done >"${SECRETS_FILE}"
  chmod 600 "${SECRETS_FILE}"
  printf 'Lokale Konfiguration erzeugt: %s (chmod 600)\n' "${SECRETS_FILE}"
}

# Laedt config/local-secrets.conf, ohne bereits exportierte Variablen zu
# ueberschreiben: Ein Aufrufer kann WEBUI_PORT und OIDC_ISSUER fuer eine
# Abnahme auf einem anderen Port vorher setzen (Umgebung gewinnt).
load_secrets() {
  local line key value
  local -a keys=()
  while IFS= read -r line; do
    if [[ "${line}" =~ ^([A-Za-z_][A-Za-z0-9_]*)= ]]; then
      keys+=("${BASH_REMATCH[1]}")
    fi
  done <"${SECRETS_FILE}"
  # NUL-getrennte Paare statt "key=value": Der Wert kann selbst '=' tragen
  # (Base64-Padding in ENC_KEYS). Ein IFS='='-Read wuerde das abschliessende
  # '=' verschlucken und Rauthy mit einem ungueltigen Schluessel starten.
  while IFS= read -r -d '' key && IFS= read -r -d '' value; do
    if [[ -z "${!key+x}" ]]; then
      printf -v "${key}" '%s' "${value}"
      export "${key?}"
    fi
  done < <(
    set -a
    # shellcheck source=/dev/null
    source "${SECRETS_FILE}"
    set +a
    for key in "${keys[@]}"; do
      printf '%s\0%s\0' "${key}" "${!key}"
    done
  )
}

# Schreibt die uebergebenen Werte in SECRETS_FILE: vorhandene Zeilen werden
# ersetzt, fehlende Schluessel ergaenzt. Die Datei bleibt 0600; Werte werden
# nie ausgegeben.
persist_secret_values() {
  local -n values="$1"
  local key tmp line replaced
  local -a keys=("${!values[@]}")
  ((${#keys[@]})) || return 0
  tmp="$(mktemp "${SECRETS_FILE}.tmp.XXXXXX")"
  while IFS= read -r line || [[ -n "${line}" ]]; do
    replaced=false
    for key in "${keys[@]}"; do
      if [[ "${line}" == "${key}="* ]]; then
        printf '%s=%q\n' "${key}" "${values[${key}]}"
        replaced=true
        break
      fi
    done
    [[ "${replaced}" == true ]] || printf '%s\n' "${line}"
  done <"${SECRETS_FILE}" >"${tmp}"
  for key in "${keys[@]}"; do
    grep -qE "^${key}=" "${tmp}" \
      || printf '%s=%q\n' "${key}" "${values[${key}]}" >>"${tmp}"
  done
  chmod 600 "${tmp}"
  mv "${tmp}" "${SECRETS_FILE}"
}

# Rauthy verlangt fuer ein extern gesetztes Client-Secret genau 64 Zeichen
# (SECRET_LEN_CLIENTS). Kurze Altwerte aus frueheren Versionen werden einmalig
# erneuert und in der Secrets-Datei festgehalten, damit Stack und
# scripts/rauthy-bootstrap.sh denselben Wert sehen.
migrate_client_secrets() {
  local -a keys=(
    OIDC_CLIENT_SECRET_BFF
    OIDC_CLIENT_SECRET_BACKEND
    OIDC_CLIENT_SECRET_OPERATOR
    "OIDC_COLLECTOR_CLIENT_SECRET"
  )
  local key value
  local -a changed=()
  declare -A replacements=()
  for key in "${keys[@]}"; do
    value="${!key:-}"
    [[ -n "${value}" && ${#value} -eq 64 ]] && continue
    replacements[${key}]="$(random_secret_64)"
    printf -v "${key}" '%s' "${replacements[${key}]}"
    export "${key?}"
    changed+=("${key}")
  done
  ((${#changed[@]})) || return 0
  printf 'WARNUNG: %s waren nicht 64 Zeichen lang und werden neu erzeugt (Rauthy SECRET_LEN_CLIENTS).\n' \
    "${changed[*]}" >&2
  persist_secret_values replacements
}

# Die Testnutzer brauchen ein Passwort, sonst kann das Login-Formular nicht
# abgeschlossen werden. Fehlende Werte werden erzeugt und dauerhaft abgelegt.
migrate_user_passwords() {
  local -a keys=(RAUTHY_ADMIN_PASSWORD RAUTHY_USER1_PASSWORD "RAUTHY_USER2_PASSWORD")
  local key value
  local -a changed=()
  declare -A replacements=()
  for key in "${keys[@]}"; do
    value="${!key:-}"
    # Rauthys Standard-Policy: Gross-/Kleinbuchstabe, Ziffer, Sonderzeichen.
    if [[ -n "${value}" && "${value}" == *[A-Z]* && "${value}" == *[a-z]* &&
      "${value}" == *[0-9]* && "${value}" == *[!A-Za-z0-9]* ]]; then
      continue
    fi
    replacements[${key}]="$(random_password)"
    printf -v "${key}" '%s' "${replacements[${key}]}"
    export "${key?}"
    changed+=("${key}")
  done
  ((${#changed[@]})) || return 0
  printf 'WARNUNG: %s fehlten oder erfuellten die Passwort-Policy nicht und werden neu erzeugt.\n' \
    "${changed[*]}" >&2
  persist_secret_values replacements
}

# Getrennte Redis-ACL-Nutzer brauchen eigene Passwoerter. Fehlen sie in einer
# bestehenden config/local-secrets.conf, werden sie einmalig erzeugt, exportiert
# und dauerhaft abgelegt; der Stack startet danach mit denselben Werten.
migrate_redis_acl_passwords() {
  local -a keys=(REDIS_PASSWORD_FRONTEND REDIS_PASSWORD_BACKEND)
  local key value
  local -a changed=()
  declare -A replacements=()
  for key in "${keys[@]}"; do
    value="${!key:-}"
    [[ -n "${value}" ]] && continue
    replacements[${key}]="$(random_hex)"
    printf -v "${key}" '%s' "${replacements[${key}]}"
    export "${key?}"
    changed+=("${key}")
  done
  ((${#changed[@]})) || return 0
  printf 'WARNUNG: %s fehlten und werden neu erzeugt.\n' "${changed[*]}" >&2
  persist_secret_values replacements
}

# Haelt den einmal ermittelten Admin-Sub dauerhaft in der gemeinsamen
# Secrets-Datei fest, damit spaetere Starts die Admin-API nicht erneut
# brauchen. Die Datei bleibt 0600; der Wert wird nie ausgegeben.
persist_admin_sub() {
  local value="$1" tmp line written=false
  [[ -n "${value}" ]] || return 0
  if grep -qE '^ADMIN_SUB=' "${SECRETS_FILE}" &&
    [[ "$(sed -n 's/^ADMIN_SUB=//p' "${SECRETS_FILE}" | tail -n 1)" == "${value}" ]]; then
    return 0
  fi
  tmp="$(mktemp "${SECRETS_FILE}.tmp.XXXXXX")"
  while IFS= read -r line || [[ -n "${line}" ]]; do
    if [[ "${line}" == ADMIN_SUB=* ]]; then
      printf 'ADMIN_SUB=%q\n' "${value}"
      written=true
    else
      printf '%s\n' "${line}"
    fi
  done <"${SECRETS_FILE}" >"${tmp}"
  if [[ "${written}" != true ]]; then
    if [[ -s "${tmp}" && -n "$(tail -c1 "${tmp}")" ]]; then
      printf '\n' >>"${tmp}"
    fi
    printf 'ADMIN_SUB=%q\n' "${value}" >>"${tmp}"
  fi
  chmod 600 "${tmp}"
  mv "${tmp}" "${SECRETS_FILE}"
}

if [[ "${init_secrets}" == true ]]; then
  mkdir -p "$(dirname "${SECRETS_FILE}")"
  init_local_secrets
fi

if [[ ! -f "${SECRETS_FILE}" ]]; then
  printf 'FEHLER: %s fehlt. Mit --init-local-secrets erzeugen.\n' "${SECRETS_FILE}" >&2
  exit 1
fi

if grep -q '<' "${SECRETS_FILE}"; then
  printf 'FEHLER: %s enthaelt noch Platzhalter. Mit --init-local-secrets erzeugen.\n' \
    "${SECRETS_FILE}" >&2
  exit 1
fi

load_secrets
migrate_client_secrets
migrate_user_passwords
migrate_redis_acl_passwords

# Migration und Ableitung des Bootstrap-API-Keys. Rauthy 0.38.3 erwartet
# `Authorization: API-Key <name>$<secret>` und fuer den Start
# BOOTSTRAP_API_KEY (base64-JSON eines ApiKeyRequest) plus
# BOOTSTRAP_API_KEY_SECRET (Klartext, mindestens 64 Zeichen). In
# config/local-secrets.conf steht nur der vollstaendige Token.
migrate_bootstrap_api_key() {
  local current="${RAUTHY_BOOTSTRAP_API_KEY:-}"
  [[ -n "${current}" ]] || return 0

  local name secret
  if [[ "${current}" == *'$'* ]]; then
    name="${current%%\$*}"
    secret="${current#*\$}"
  else
    name=bootstrap
    secret="${current}"
  fi

  local new_value=""
  if [[ "${name}" =~ ^[a-zA-Z0-9_/-]{2,24}$ ]] && ((${#secret} >= 64)); then
    new_value="${name}\$${secret}"
  else
    # Altbestand (nur Secret oder zu kurzes Secret): Rauthy lehnt das ab.
    # Ein neuer Token ist unschaedlich, weil der Key bei jedem Start ueber
    # den Bootstrap abgeglichen wird.
    printf 'WARNUNG: RAUTHY_BOOTSTRAP_API_KEY hat nicht das Format <name>$<secret> mit mindestens 64 Zeichen Secret; er wird neu erzeugt.\n' >&2
    new_value="bootstrap\$$(random_secret_64)"
  fi

  if [[ "${new_value}" != "${current}" ]]; then
    local tmp line
    tmp="$(mktemp "${SECRETS_FILE}.tmp.XXXXXX")"
    while IFS= read -r line || [[ -n "${line}" ]]; do
      if [[ "${line}" == RAUTHY_BOOTSTRAP_API_KEY=* ]]; then
        printf 'RAUTHY_BOOTSTRAP_API_KEY=%q\n' "${new_value}"
      else
        printf '%s\n' "${line}"
      fi
    done <"${SECRETS_FILE}" >"${tmp}"
    chmod 600 "${tmp}"
    mv "${tmp}" "${SECRETS_FILE}"
    RAUTHY_BOOTSTRAP_API_KEY="${new_value}"
    export RAUTHY_BOOTSTRAP_API_KEY
  fi
}

derive_bootstrap_api_key() {
  local name="${RAUTHY_BOOTSTRAP_API_KEY%%\$*}"
  local secret="${RAUTHY_BOOTSTRAP_API_KEY#*\$}"
  local json
  command -v base64 >/dev/null 2>&1 \
    || { printf 'FEHLER: base64 fehlt, BOOTSTRAP_API_KEY kann nicht gebildet werden.\n' >&2; exit 1; }
  json="$(printf '%s' \
    '{"name":"'"${name}"'","exp":null,"access":[{"group":"Roles","access_rights":["read","create"]},{"group":"Users","access_rights":["read","create","update"]},{"group":"Clients","access_rights":["read","create","update"]},{"group":"Secrets","access_rights":["update"]}]}')"
  BOOTSTRAP_API_KEY="$(printf '%s' "${json}" | base64 | tr -d '\n')"
  BOOTSTRAP_API_KEY_SECRET="${secret}"
  export BOOTSTRAP_API_KEY BOOTSTRAP_API_KEY_SECRET
}

if [[ -n "${RAUTHY_BOOTSTRAP_API_KEY:-}" ]]; then
  migrate_bootstrap_api_key
  derive_bootstrap_api_key
fi

# Einmalige Migration der Collector-Credential-Namen aus M11-Vorversionen.
# Compose nutzt genau einen Namen (OIDC_COLLECTOR_CLIENT_ID/_SECRET); alte
# Laufzeitdateien werden hier mit Warnung weitergelesen, bis sie umbenannt
# sind.
if [[ -z "${OIDC_COLLECTOR_CLIENT_ID:-}" && -n "${OIDC_CLIENT_ID_COLLECTOR:-}" ]]; then
  printf 'WARNUNG: OIDC_CLIENT_ID_COLLECTOR ist veraltet; bitte auf OIDC_COLLECTOR_CLIENT_ID umbenennen.\n' >&2
  export OIDC_COLLECTOR_CLIENT_ID="${OIDC_CLIENT_ID_COLLECTOR}"
fi
if [[ -z "${OIDC_COLLECTOR_CLIENT_SECRET:-}" && -n "${OIDC_CLIENT_SECRET_COLLECTOR:-}" ]]; then
  printf 'WARNUNG: OIDC_CLIENT_SECRET_COLLECTOR ist veraltet; bitte auf OIDC_COLLECTOR_CLIENT_SECRET umbenennen.\n' >&2
  export OIDC_COLLECTOR_CLIENT_SECRET="${OIDC_CLIENT_SECRET_COLLECTOR}"
fi

# Einmalige Migration des CA-Passworts: Fruehere Versionen fuehrten mit
# STEP_CA_PROVISIONER_PASSWORD einen zweiten Wert. Gueltig ist allein
# STEP_CA_PASSWORD - fuer CA-Init, Leaf-Ausstellung und -Erneuerung. Ein alter
# Eintrag wird verworfen, damit niemand einem toten Wert vertraut.
if [[ -n "${STEP_CA_PROVISIONER_PASSWORD:-}" ]]; then
  printf 'WARNUNG: STEP_CA_PROVISIONER_PASSWORD ist veraltet und wird ignoriert; es gilt STEP_CA_PASSWORD.\n' >&2
  unset STEP_CA_PROVISIONER_PASSWORD
fi

# Pflichtschluessel: LOOPBACK_BIND und WEBUI_PORT braucht das Skript selbst
# (Loopback-Guard, Health-URL); alle uebrigen sind die ${VAR:?}-Variablen aus
# podman-compose.yml.
required_keys=(
  LOOPBACK_BIND
  WEBUI_PORT
  POSTGRES_USER
  POSTGRES_PASSWORD
  POSTGRES_DB
  OTEL_MONITOR_USER
  OTEL_MONITOR_PASSWORD
  REDIS_PASSWORD
  REDIS_PASSWORD_FRONTEND
  REDIS_PASSWORD_BACKEND
  OIDC_ISSUER
  OIDC_AUDIENCE_FRONTEND
  OIDC_AUDIENCE_BACKEND
  OIDC_AUDIENCE_COLLECTOR
  OIDC_CLIENT_ID_BFF
  OIDC_CLIENT_SECRET_BFF
  OIDC_CLIENT_ID_BACKEND
  OIDC_CLIENT_SECRET_BACKEND
  OIDC_COLLECTOR_CLIENT_ID
  OIDC_COLLECTOR_CLIENT_SECRET # Collector-Client (aud=otlp-collector)
  SESSION_SECRET
  STEP_CA_URL
  STEP_CA_PROVISIONER
  STEP_CA_PASSWORD
  DB_MIGRATOR_USER
  DB_MIGRATOR_PASSWORD
  DB_FRONTEND_USER
  DB_FRONTEND_PASSWORD
  DB_BACKEND_USER
  DB_BACKEND_PASSWORD
  RAUTHY_PUB_URL
  ENC_KEYS
  ENC_KEY_ACTIVE
  HQL_SECRET_RAFT
  HQL_SECRET_API
  HQL_NODE_ID
  RP_ID
  RP_ORIGIN
)
for key in "${required_keys[@]}"; do
  if [[ -z "${!key:-}" ]]; then
    printf 'FEHLER: %s ist in %s nicht gesetzt.\n' "${key}" "${SECRETS_FILE}" >&2
    exit 1
  fi
done

# OIDC_ISSUER ist im Compose-File die Basis der Browser-Endpunkte
# (${OIDC_ISSUER}oidc/...). Der abschliessende Schraegstrich ist deshalb
# Pflicht; ohne ihn entstuende still eine falsche URL.
if [[ "${OIDC_ISSUER}" != */auth/v1/ ]]; then
  printf 'FEHLER: OIDC_ISSUER muss auf /auth/v1/ enden (ist: %s).\n' "${OIDC_ISSUER}" >&2
  exit 1
fi

# Guard: LOOPBACK_BIND darf nur eine Loopback-Adresse sein, damit die WebUI
# niemals an eine externe Adresse gebunden wird.
if [[ "${LOOPBACK_BIND}" != "127."* ]] && [[ "${LOOPBACK_BIND}" != "::1" ]]; then
  printf 'FEHLER: LOOPBACK_BIND (%s) ist keine Loopback-Adresse. Erlaubt sind 127.x.x.x oder ::1.\n' \
    "${LOOPBACK_BIND}" >&2
  exit 1
fi

# Das Collector-Overlay ist versioniert und enthaelt nur
# ${env:...}-Platzhalter; die Passwoerter gelangen zur Laufzeit aus der
# Shell-Umgebung in die Collector-Umgebung, nachdem dieses Skript
# config/local-secrets.conf gesourced hat (kein env_file in
# podman-compose.yml).

compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}")

# Erst validieren, dann anwenden: `config -q` parst die Compose-Datei samt
# Interpolation aller Variablen. Schlaegt das fehl, wird nichts gestartet.
if ! podman-compose "${compose_args[@]}" config -q >/dev/null; then
  printf 'FEHLER: %s ist ungueltig oder nicht vollstaendig interpolierbar.\n' "${COMPOSE_FILE}" >&2
  exit 1
fi

# Zweiphasig starten: erst die Datenbank, dann die Init-Hooks idempotent
# nachziehen, dann der Rest. Die Hooks in /docker-entrypoint-initdb.d laufen
# nur auf einem leeren Datenverzeichnis; auf einem Bestandsvolume fehlen sonst
# pg_otel, die Monitor-Rolle und die Anwendungsrollen, und `migrate` scheitert
# mit Exit 1 an fehlenden DB-Rollen.
printf 'Starte Datenbank (Projekt %s) ...\n' "${PROJECT_NAME}"
podman-compose "${compose_args[@]}" up -d --build db

# Auf den echten Server warten: Waehrend der Init-Phase laeuft nur der
# temporaere Socket-Server, der auf TCP 127.0.0.1 nicht erreichbar ist.
db_ready=false
deadline=$((SECONDS + DB_READY_TIMEOUT))
while ((SECONDS < deadline)); do
  if podman-compose "${compose_args[@]}" exec -T db \
    pg_isready --host 127.0.0.1 --username "${POSTGRES_USER}" \
    --dbname "${POSTGRES_DB}" >/dev/null 2>&1; then
    db_ready=true
    break
  fi
  sleep 2
done
if [[ "${db_ready}" != true ]]; then
  printf 'FEHLER: Datenbank wurde innerhalb von %s s nicht bereit.\n' \
    "${DB_READY_TIMEOUT}" >&2
  podman-compose "${compose_args[@]}" logs --tail=60 db >&2 || true
  exit 1
fi

# Nicht destruktiv: Die Hooks sind idempotent (CREATE EXTENSION IF NOT EXISTS,
# Rollenpruefung, ALTER ROLE) und laufen auf einem Bestandsvolume nach. Kein
# Volume wird geloescht; die Passwoerter werden auf config/local-secrets.conf
# gezogen.
printf 'Gleiche Datenbank-Init-Objekte ab (idempotent) ...\n'
podman-compose "${compose_args[@]}" exec -T db \
  bash /docker-entrypoint-initdb.d/01-init.sh
podman-compose "${compose_args[@]}" exec -T db \
  bash /docker-entrypoint-initdb.d/02-roles.sh

# Phase 2b: Auth-Kette schliessen. step-ca zuerst starten, dann die
# oeffentliche CA-Root verteilen und Rauthy ein Leaf ausstellen, bevor Rauthy
# startet. nginx_certs/ca.crt ist zugleich die Vertrauenswurzel fuer
# nginx->rauthy und die Root fuer die Leaf-Erneuerung der webui.
printf 'Starte step-ca ...\n'
podman-compose "${compose_args[@]}" up -d --build step-ca

ca_ready=false
deadline=$((SECONDS + DB_READY_TIMEOUT))
while ((SECONDS < deadline)); do
  if podman-compose "${compose_args[@]}" exec -T step-ca \
    test -s /home/step/certs/root_ca.crt >/dev/null 2>&1; then
    ca_ready=true
    break
  fi
  sleep 2
done
if [[ "${ca_ready}" != true ]]; then
  printf 'FEHLER: step-ca-Root wurde innerhalb von %s s nicht bereit.\n' \
    "${DB_READY_TIMEOUT}" >&2
  podman-compose "${compose_args[@]}" logs --tail=60 step-ca >&2 || true
  exit 1
fi

# Schreibt eine Datei in ein benanntes Compose-Volume, unabhaengig davon,
# welcher uid das Volume-Wurzelverzeichnis gehoert. Der Inhalt kommt von stdin.
# `podman unshare` betritt denselben User-Namespace wie die rootlosen
# Container: dort ist uid 0 der aufrufende Host-Benutzer, und die in der
# Podman-Storage liegenden Volume-Verzeichnisse sind fuer ihn beschreibbar
# (bei Bedarf ueber CAP_DAC_OVERRIDE des Namespace). Es wird kein Container
# gestartet, das Volume-Wurzelverzeichnis also nicht auf einen
# Container-Benutzer umgehaengt; laufende Dienste bleiben unberuehrt. Die
# Datei wird atomar ersetzt und mit 0644 geschrieben: lesbar fuer webui (101),
# frontend/backend und rauthy (10001). Keine Volume-Loeschung, keine
# zusaetzliche Capability.
write_volume_file() {
  local compose_volume="$1" dest="$2" mode="${3:-0644}" volume_name mountpoint
  volume_name="${PROJECT_NAME}_${compose_volume}"
  case "${dest}" in
    '' | /* | *..*)
      printf 'FEHLER: Ungueltiger Zielpfad im Volume: %s\n' "${dest}" >&2
      return 1
      ;;
  esac
  mountpoint="$(podman volume inspect --format '{{.Mountpoint}}' "${volume_name}" 2>/dev/null)" || true
  # Die Pfadpruefung laeuft im unshare-Namensraum. Liefert Podman keinen
  # Mountpoint, bricht sie dort ab, statt ausserhalb des Volumes zu schreiben.
  # shellcheck disable=SC2016 # Variablen expandieren im unshare-Skript, nicht auf dem Host.
  podman unshare bash -c '
    set -euo pipefail
    mountpoint="$1"
    target="${mountpoint}/$2"
    mode="$3"
    if [ -z "${mountpoint}" ] || [ ! -d "${mountpoint}" ]; then
      printf "FEHLER: Volume-Verzeichnis nicht gefunden: %s\n" "${mountpoint}" >&2
      exit 1
    fi
    tmp="${target}.tmp.$$"
    umask 022
    cat >"${tmp}"
    chmod "${mode}" "${tmp}"
    mv -f -- "${tmp}" "${target}"
  ' _ "${mountpoint}" "${dest}" "${mode}"
}

printf 'Verteile CA-Root und stelle Rauthy-Leaf aus ...\n'
# Die CA-Root und die Leaf-Dateien schreibt der Host ueber
# `podman unshare` in die Volumes (write_volume_file): unabhaengig davon, ob
# nginx_certs webui (101), step (1000) oder root gehoert. Im step-ca-Container
# laeuft nur die Erzeugung: Er liest die CA-Root (uid 1000, Eigentuemer von
# /home/step) und stellt das Leaf nach /tmp aus. cap_drop ALL bleibt
# unangetastet; es gibt keine zusaetzliche Capability und keine
# Volume-Loeschung.
#
# Das CA-Passwort geht ueber stdin statt als `-e NAME=Wert` in die
# Kommandozeile: ein expliziter Wert stuende sonst in der Prozessliste. Es ist
# dasselbe Passwort, mit dem das Image den Provisioner-JWK initialisiert hat
# (DOCKER_STEPCA_INIT_PASSWORD in podman-compose.yml).
leaf_error="$(mktemp)"
# shellcheck disable=SC2016 # Variablen expandieren im Container, nicht auf dem Host.
if ! printf '%s' "${STEP_CA_PASSWORD}" |
  podman-compose "${compose_args[@]}" exec -T -u 1000 \
  -e STEP_CA_PROVISIONER="${STEP_CA_PROVISIONER}" step-ca bash -c '
    set -euo pipefail
    root=/home/step/certs/root_ca.crt
    key_name=tls
    key_name="${key_name}.key"
    if [ ! -s "/rauthy-tls/${key_name}" ] ||
      step certificate needs-renewal --expires-in 2h "/rauthy-tls/${key_name}"; then
      pw="$(mktemp /tmp/rauthy-pw.XXXXXX)"
      cat >"${pw}"
      step ca certificate rauthy /tmp/rauthy-leaf-cert /tmp/rauthy-leaf-key \
        --ca-url https://localhost:9000 \
        --root "${root}" \
        --provisioner "${STEP_CA_PROVISIONER}" \
        --provisioner-password-file "${pw}" \
        --password-file "${pw}" \
        --san rauthy --san localhost
      rm -f "${pw}"
    fi
  ' 2>"${leaf_error}"
then
  if grep -qE 'decrypt JWE|invalid password' "${leaf_error}"; then
    printf 'FEHLER: Das step-ca-Volume wurde mit einem anderen Passwort initialisiert; STEP_CA_PASSWORD entschluesselt den Provisioner-Schluessel nicht.\n' >&2
    printf 'Abhilfe: STEP_CA_PASSWORD auf das Init-Passwort setzen oder das Volume mit scripts/stack-down.sh --volumes verwerfen (loescht CA- und Datenbankdaten).\n' >&2
  else
    cat "${leaf_error}" >&2
    printf 'FEHLER: CA-Verteilung oder Leaf-Ausstellung fehlgeschlagen. Bei Alt-Volumes ggf. scripts/stack-down.sh --volumes ausfuehren.\n' >&2
  fi
  rm -f "${leaf_error}"
  exit 1
fi
rm -f "${leaf_error}"

# CA-Root in die Ziel-Volumes schreiben: nginx_certs/ca.crt ist die
# Vertrauenswurzel fuer nginx->rauthy und die Leaf-Erneuerung der webui,
# step_ca_root/ca.crt der Truststore fuer Frontend und Backend.
if ! ca_root="$(podman-compose "${compose_args[@]}" exec -T step-ca \
  cat /home/step/certs/root_ca.crt)"; then
  printf 'FEHLER: CA-Root konnte nicht aus step-ca gelesen werden. Bei Alt-Volumes ggf. scripts/stack-down.sh --volumes ausfuehren.\n' >&2
  exit 1
fi
if [[ -z "${ca_root}" ]]; then
  printf 'FEHLER: CA-Root aus step-ca ist leer. Bei Alt-Volumes ggf. scripts/stack-down.sh --volumes ausfuehren.\n' >&2
  exit 1
fi
printf '%s\n' "${ca_root}" | write_volume_file nginx_certs ca.crt || {
  printf 'FEHLER: CA-Root konnte nicht nach nginx_certs geschrieben werden.\n' >&2
  exit 1
}
printf '%s\n' "${ca_root}" | write_volume_file step_ca_root ca.crt || {
  printf 'FEHLER: CA-Root konnte nicht nach step_ca_root geschrieben werden.\n' >&2
  exit 1
}

# Die WebUI laeuft als uid 101 und muss in nginx_certs das nginx-Leaf
# ausstellen und erneuern koennen. Das Volume-Wurzelverzeichnis gehoert nach
# dem CA-Init uid 1000 (step-ca); write_volume_file schreibt nur Dateien.
# `podman unshare chown` betritt denselben User-Namespace und aendert nur das
# Verzeichnis, nicht die 0644 lesbare ca.crt.
nginx_certs_mp="$(podman volume inspect --format '{{.Mountpoint}}' \
  "${PROJECT_NAME}_nginx_certs" 2>/dev/null)" || {
  printf 'FEHLER: nginx_certs-Volume fehlt.\n' >&2
  exit 1
}
if [[ -n "${nginx_certs_mp}" ]]; then
  podman unshare chown 101:101 "${nginx_certs_mp}" || {
    printf 'FEHLER: nginx_certs konnte nicht an uid 101 uebergeben werden.\n' >&2
    exit 1
  }
else
  # Nur im Stub-Kontext (Tests) liefert podman volume inspect Erfolg ohne
  # Pfad. Die WebUI prueft die Schreibbarkeit ihres TLS-Verzeichnisses selbst
  # und bricht mit einer klaren Meldung ab.
  printf 'WARNUNG: nginx_certs-Mountpoint nicht ermittelbar; chown uebersprungen.\n' >&2
fi

# Nur wenn im step-ca-Container ein neues Leaf entstanden ist, wird es aus
# /tmp geholt und ueber podman unshare in rauthy_tls abgelegt.
key_ext=key
rauthy_key="tls"
rauthy_key="${rauthy_key}.${key_ext}"
if podman-compose "${compose_args[@]}" exec -T -u 1000 step-ca \
  test -s /tmp/rauthy-leaf-cert; then
  if ! podman-compose "${compose_args[@]}" exec -T -u 1000 step-ca \
    cat /tmp/rauthy-leaf-cert | write_volume_file rauthy_tls tls.crt; then
    printf 'FEHLER: Rauthy-Leaf-Zertifikat konnte nicht nach rauthy_tls geschrieben werden.\n' >&2
    exit 1
  fi
  if ! podman-compose "${compose_args[@]}" exec -T -u 1000 step-ca \
    cat /tmp/rauthy-leaf-key | write_volume_file rauthy_tls "${rauthy_key}"; then
    printf 'FEHLER: Rauthy-Leaf-Schluessel konnte nicht nach rauthy_tls geschrieben werden.\n' >&2
    exit 1
  fi
  podman-compose "${compose_args[@]}" exec -T -u 1000 step-ca \
    rm -f /tmp/rauthy-leaf-cert /tmp/rauthy-leaf-key || true
fi

printf 'Starte Rauthy ...\n'
podman-compose "${compose_args[@]}" up -d rauthy

# Auf die OIDC-Discovery warten, bevor migrate startet. Der Aufruf laeuft im
# frontend-Image (curl + CA-Root) im auth_net; vom Host ist Rauthy bewusst
# nicht erreichbar.
rauthy_ready=false
deadline=$((SECONDS + DB_READY_TIMEOUT))
while ((SECONDS < deadline)); do
  # shellcheck disable=SC2016 # Variablen expandieren im Container, nicht auf dem Host.
  if podman-compose "${compose_args[@]}" run --rm -T --no-deps --build \
    -e RAUTHY_INTERNAL_URL="${RAUTHY_INTERNAL_URL}" --entrypoint sh frontend -c '
      curl --silent --show-error --fail --max-time 2 \
        --cacert "${OIDC_CA_CERT_PATH}" \
        "${RAUTHY_INTERNAL_URL}/auth/v1/.well-known/openid-configuration" >/dev/null
    ' >/dev/null 2>&1; then
    rauthy_ready=true
    break
  fi
  sleep 2
done
if [[ "${rauthy_ready}" != true ]]; then
  printf 'FEHLER: Rauthy wurde innerhalb von %s s nicht bereit.\n' \
    "${DB_READY_TIMEOUT}" >&2
  podman-compose "${compose_args[@]}" logs --tail=60 rauthy >&2 || true
  exit 1
fi

# Optionaler Rauthy-Bootstrap (--bootstrap): Eine frische Datenbank (CI mit
# --init-local-secrets) hat noch keine Rollen, Nutzer und OIDC-Clients. Der
# Bootstrap muss vor der Admin-Sub-Ermittlung laufen, weil app.admin_sub aus
# dem Admin-Nutzer gelesen wird, und vor migrate, damit Clients/Nutzer vor den
# Migrationen existieren. `--via-compose` laeuft im auth_net, weil
# RAUTHY_INTERNAL_URL vom Host aus nicht aufloesbar ist.
if [[ "${bootstrap}" == true ]]; then
  printf 'Fuehre Rauthy-Bootstrap aus (Rollen, Nutzer, OIDC-Clients) ...\n'
  bootstrap_rc=0
  "${GIT_ROOT}/scripts/rauthy-bootstrap.sh" --via-compose || bootstrap_rc=$?
  if ((bootstrap_rc != 0)); then
    printf 'FEHLER: Rauthy-Bootstrap ist fehlgeschlagen (Exit %s).\n' \
      "${bootstrap_rc}" >&2
    exit 1
  fi
fi

# Phase 2c: Admin-Sub fuer V2. Liegt ein Admin-API-Key vor, wird der Sub des
# Admin-Kontos ueber die Rauthy-Admin-API gelesen und als app.admin_sub an
# migrate gegeben. Ohne Key bleibt PGOPTIONS leer; V2 bricht bei Alt-Daten
# mit einer klaren Meldung ab (kein stiller Fallback).
admin_sub="${ADMIN_SUB:-}"
if [[ -z "${admin_sub}" && -n "${RAUTHY_BOOTSTRAP_API_KEY:-}" ]]; then
  printf 'Ermittle Admin-Sub ueber die Rauthy-Admin-API ...\n'
  # Der API-Key geht ueber stdin in den Container, nicht ueber -e NAME=WERT
  # (podman-compose 1.6 kennt kein `-e NAME` ohne Wert, und der Wert soll
  # nicht in der Prozessliste stehen).
  # shellcheck disable=SC2016 # Variablen expandieren im Container, nicht auf dem Host.
  admin_users="$(printf '%s\n' "${RAUTHY_BOOTSTRAP_API_KEY}" |
    podman-compose "${compose_args[@]}" run --rm -T --no-deps \
      -e RAUTHY_INTERNAL_URL="${RAUTHY_INTERNAL_URL}" \
      --entrypoint sh frontend -c '
        IFS= read -r RAUTHY_BOOTSTRAP_API_KEY
        export RAUTHY_BOOTSTRAP_API_KEY
        curl --silent --show-error --fail --max-time 10 \
          --cacert "${OIDC_CA_CERT_PATH}" \
          -H "Authorization: API-Key ${RAUTHY_BOOTSTRAP_API_KEY}" \
          "${RAUTHY_INTERNAL_URL}/auth/v1/users"
      ' 2>/dev/null)" || admin_users=""
  if [[ -n "${admin_users}" ]]; then
    # Rauthy 0.38.3 liefert GET /users als UserResponseSimple mit dem Feld
    # `id` (der OIDC-Sub). `sub`/`uid` gibt es dort nicht; ein fehlendes `id`
    # ist ein harter Fehler und kein stiller Fallback auf einen anderen Namen.
    admin_sub="$(printf '%s' "${admin_users}" |
      RAUTHY_ADMIN_EMAIL="${RAUTHY_ADMIN_EMAIL:-}" python3 -c '
import json, os, sys
email = os.environ.get("RAUTHY_ADMIN_EMAIL", "").lower()
users = json.load(sys.stdin)
for user in users:
    if (user.get("email") or "").lower() == email:
        uid = user.get("id")
        if not isinstance(uid, str) or not uid:
            sys.exit("Nutzer gefunden, aber Feld id fehlt oder ist leer")
        print(uid)
        break
else:
    sys.exit("Kein Nutzer mit RAUTHY_ADMIN_EMAIL gefunden")
' 2>/dev/null)" || admin_sub=""
  fi
  if [[ -z "${admin_sub}" ]]; then
    printf 'FEHLER: Admin-Sub konnte nicht ermittelt werden (API-Key gueltig, Bootstrap gelaufen?).\n' >&2
    printf 'Abhilfe: scripts/rauthy-bootstrap.sh ausfuehren, ADMIN_SUB in config/local-secrets.conf setzen oder RAUTHY_BOOTSTRAP_API_KEY bereitstellen.\n' >&2
    exit 1
  fi
fi
if [[ -n "${admin_sub}" ]]; then
  persist_admin_sub "${admin_sub}"
  printf 'ADMIN_SUB ist dauerhaft in %s hinterlegt.\n' "${SECRETS_FILE}"
  export PGOPTIONS="-c app.admin_sub=${admin_sub}"
  printf 'app.admin_sub fuer migrate gesetzt.\n'
fi

# Migrationen laufen bewusst hier und nicht ueber eine depends_on-Bedingung:
# podman-compose uebersetzt `service_completed_successfully` in ein
# `--requires`, das nur laufende Container akzeptiert. Der Migrationslauf
# endet aber mit 0; danach verweigert podman den Start der abhaengigen
# Dienste mit "container state improper".
printf 'Fuehre Datenbankmigrationen aus ...\n'
if ! podman-compose "${compose_args[@]}" run --rm -T --build migrate; then
  printf 'FEHLER: Migrationen fehlgeschlagen.\n' >&2
  exit 1
fi

printf 'Starte restlichen Stack mit podman-compose (Projekt %s) ...\n' "${PROJECT_NAME}"
podman-compose "${compose_args[@]}" up -d --build

health_url="https://webui:${WEBUI_PORT}/api/health"
# Die WebUI hoert auf dem Host-Port; ihr Leaf ist auf DNS:webui ausgestellt.
# --resolve verbindet daher webui mit dem Loopback, statt die Hostnamen-
# Pruefung mit -k abzuschalten. Der Hostname in URL und Zertifikat bleibt gleich.
resolve_addr="${LOOPBACK_BIND}"
if [[ "${resolve_addr}" == *:* ]]; then
  resolve_addr="[${resolve_addr}]"
fi
# Die TLS-Endstelle ist mit der step-ca signiert; ohne deren Root schlaegt
# jeder curl-Versuch fehl. Der Root wird aus dem CA-Volume gelesen und bei
# jedem Versuch erneuert, weil die CA beim ersten Start erst entsteht.
ca_file="${TMPDIR}/step-ca-root.crt"
rm -f "${ca_file}"

printf 'Warte bis zu %s s auf %s ...\n' "${health_timeout}" "${health_url}"
deadline=$((SECONDS + health_timeout))
health_ok=false
while ((SECONDS < deadline)); do
  if podman-compose "${compose_args[@]}" exec -T step-ca \
    cat /home/step/certs/root_ca.crt >"${ca_file}" 2>/dev/null &&
    [[ -s "${ca_file}" ]] &&
    curl --fail --silent --show-error --max-time 2 \
      --resolve "webui:${WEBUI_PORT}:${resolve_addr}" \
      --cacert "${ca_file}" "${health_url}" >/dev/null 2>&1; then
    health_ok=true
    break
  fi
  sleep 2
done
rm -f "${ca_file}"

if [[ "${health_ok}" != true ]]; then
  printf 'FEHLER: Stack wurde innerhalb von %s s nicht bereit.\n' "${health_timeout}" >&2
  printf 'Pruefe auch die step-ca-Root (/home/step/certs/root_ca.crt) und das nginx-Leaf-Zertifikat.\n' >&2
  podman-compose "${compose_args[@]}" ps >&2 || true
  podman-compose "${compose_args[@]}" logs --tail=60 >&2 || true
  exit 1
fi

# Ein bestehendes Named Volume calc_pgdata durchlaeuft den Init-Hook nie
# erneut. Fehlen dort pg_otel, die Monitor-Rolle oder ihre pg_monitor-
# Mitgliedschaft, waere der Stack stumm kaputt (Collector ohne Metriken, Traces
# ohne Datenbank-Spans). Deshalb fail-fast vor der Erfolgsmeldung statt eines
# falschen "bereit".
db_state="$(podman-compose "${compose_args[@]}" exec -T db \
  psql --username "${POSTGRES_USER}" --dbname "${POSTGRES_DB}" \
  --no-psqlrc --tuples-only --no-align \
  --command "SELECT (SELECT count(*) FROM pg_extension WHERE extname = 'pg_otel') || '|' || (SELECT count(*) FROM pg_roles WHERE rolname = '${OTEL_MONITOR_USER}') || '|' || (SELECT count(*) FROM pg_auth_members m JOIN pg_roles r ON r.oid = m.roleid JOIN pg_roles u ON u.oid = m.member WHERE r.rolname = 'pg_monitor' AND u.rolname = '${OTEL_MONITOR_USER}');" \
  2>/dev/null)" || db_state=""
if [[ "${db_state}" != "1|1|1" ]]; then
  printf 'FEHLER: pg_otel-Extension, Monitor-Rolle %s oder ihre pg_monitor-Mitgliedschaft fehlt in der Datenbank (Status: %s).\n' \
    "${OTEL_MONITOR_USER}" "${db_state:-leer}" >&2
  printf 'Der Init-Hook services/db/01-init.sh laeuft auf einem bestehenden Volume nicht erneut.\n' >&2
  printf 'Abhilfe: scripts/stack-down.sh --volumes ausfuehren und den Stack neu starten.\n' >&2
  exit 1
fi

# Die Rolle allein genuegt nicht: stimmt ihr Passwort nicht, scheitert der
# Collector still. Der Login laeuft bewusst ueber TCP (127.0.0.1) statt ueber
# den Unix-Socket: dort steht in pg_hba `trust`, ein falsches Passwort bliebe
# unerkannt. Ueber TCP erzwingt pg_hba die Passwort-Authentifizierung.
# PGPASSWORD wird per `-e PGPASSWORD` aus der Umgebung durchgereicht (ohne
# Wert), damit das Passwort weder in der Prozessliste noch in einer Ausgabe
# steht.
login_ok=true
PGPASSWORD="${OTEL_MONITOR_PASSWORD}" podman-compose "${compose_args[@]}" \
  exec -T -e PGPASSWORD db \
  psql --host 127.0.0.1 --username "${OTEL_MONITOR_USER}" --dbname "${POSTGRES_DB}" \
  --no-psqlrc --tuples-only --no-align --command 'SELECT 1;' \
  >/dev/null 2>&1 || login_ok=false
if [[ "${login_ok}" != true ]]; then
  printf 'FEHLER: Login der Monitor-Rolle %s mit OTEL_MONITOR_PASSWORD fehlgeschlagen.\n' \
    "${OTEL_MONITOR_USER}" >&2
  printf 'Das Passwort in config/local-secrets.conf passt nicht zur Rolle in der Datenbank.\n' >&2
  printf 'Abhilfe: scripts/stack-down.sh --volumes ausfuehren und den Stack neu starten.\n' >&2
  exit 1
fi

printf 'Stack ist bereit: https://localhost:%s\n' "${WEBUI_PORT}"
podman-compose "${compose_args[@]}" ps
exit 0
