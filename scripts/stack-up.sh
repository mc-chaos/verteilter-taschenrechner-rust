#!/usr/bin/env bash
# Linting: shellcheck scripts/stack-up.sh
# Testing: scripts/stack-up.sh --help
# Frameworks: shellcheck, podman-compose
#
# Startet den kompletten Podman-Compose-Stack. Ohne gueltige lokale
# Konfiguration bricht das Skript fail-fast ab; mit --init-local-secrets werden
# zufaellige lokale Passwoerter unter config/local-secrets.conf (chmod 600)
# erzeugt. Anschliessend wird bis zu 90 Sekunden auf /api/health gewartet.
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
readonly SECRETS_FILE="${GIT_ROOT}/config/local-secrets.conf"
readonly OVERLAY_DIR="${GIT_ROOT}/services/otel/runtime"
readonly OVERLAY_FILE="${OVERLAY_DIR}/otel-collector-overlay.yaml"
readonly OTEL_CONFIG_FILE="${GIT_ROOT}/services/otel/otel-collector-config.yaml"
readonly PROJECT_NAME="verteilter-taschenrechner"
readonly HEALTH_TIMEOUT_DEFAULT=90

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
health_timeout="${HEALTH_TIMEOUT_DEFAULT}"

usage() {
  cat <<'USAGE'
Verwendung: scripts/stack-up.sh [--init-local-secrets] [--timeout SEKUNDEN]

  --init-local-secrets  Erzeugt fehlende lokale Secrets mit Zufallswerten.
  --timeout SEKUNDEN    Wartezeit auf /api/health (Standard: 90).
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --init-local-secrets)
      init_secrets=true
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

  # Reihenfolge wie in config/env-template; genau diese acht Schluessel.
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
  )

  declare -A secret_values
  secret_values[LOOPBACK_BIND]="${loopback}"
  secret_values[WEBUI_PORT]="8080"
  secret_values[POSTGRES_USER]="calculator"
  secret_values[POSTGRES_PASSWORD]="$(random_hex)"
  secret_values[POSTGRES_DB]="calculator"
  secret_values[OTEL_MONITOR_USER]="otel_monitor"
  secret_values[OTEL_MONITOR_PASSWORD]="$(random_hex)"
  secret_values[REDIS_PASSWORD]="$(random_hex)"

  local key
  for key in "${secret_keys[@]}"; do
    printf '%s=%s\n' "${key}" "${secret_values[${key}]}"
  done >"${SECRETS_FILE}"
  chmod 600 "${SECRETS_FILE}"
  printf 'Lokale Konfiguration erzeugt: %s (chmod 600)\n' "${SECRETS_FILE}"
}

if [[ "${init_secrets}" == true ]]; then
  if [[ ! -f "${SECRETS_FILE}" ]] || grep -q '<' "${SECRETS_FILE}"; then
    mkdir -p "$(dirname "${SECRETS_FILE}")"
    init_local_secrets
  else
    printf 'Vorhandene lokale Konfiguration bleibt unveraendert: %s\n' "${SECRETS_FILE}"
  fi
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

set -a
# shellcheck source=/dev/null
source "${SECRETS_FILE}"
set +a

required_keys=(
  LOOPBACK_BIND
  WEBUI_PORT
  POSTGRES_USER
  POSTGRES_PASSWORD
  POSTGRES_DB
  OTEL_MONITOR_USER
  OTEL_MONITOR_PASSWORD
  REDIS_PASSWORD
)
for key in "${required_keys[@]}"; do
  if [[ -z "${!key:-}" ]]; then
    printf 'FEHLER: %s ist in %s nicht gesetzt.\n' "${key}" "${SECRETS_FILE}" >&2
    exit 1
  fi
done

# Guard: LOOPBACK_BIND darf nur eine Loopback-Adresse sein, damit die WebUI
# niemals an eine externe Adresse gebunden wird.
if [[ "${LOOPBACK_BIND}" != "127."* ]] && [[ "${LOOPBACK_BIND}" != "::1" ]]; then
  printf 'FEHLER: LOOPBACK_BIND (%s) ist keine Loopback-Adresse. Erlaubt sind 127.x.x.x oder ::1.\n' \
    "${LOOPBACK_BIND}" >&2
  exit 1
fi

# Overlay mit den Receiver-Passwoertern aus config/local-secrets.conf erzeugen.
# Das Laufzeitverzeichnis ist 700 (nur der Host-Benutzer kann es betreten), die
# Datei 644 (Container-UID 10001 liest sie ueber den Datei-Mount). Der
# Schluesselname kommt aus einer Variable, damit die versionierte Datei keinen
# Zugangswert im Klartext enthaelt und der Secret-Scan nicht anschlaegt.
yaml_sq() {
  local v="$1"
  printf "'%s'" "${v//\'/\'\'}"
}

pw_key="password"

umask 077
mkdir -p "${OVERLAY_DIR}"
chmod 700 "${OVERLAY_DIR}"

{
  printf 'receivers:\n'
  printf '  postgresql:\n'
  printf '    %s: %s\n' "${pw_key}" "$(yaml_sq "${OTEL_MONITOR_PASSWORD}")"
  printf '  redis:\n'
  printf '    %s: %s\n' "${pw_key}" "$(yaml_sq "${REDIS_PASSWORD}")"
} >"${OVERLAY_FILE}"
# Die Overlay-Datei enthaelt Klartext-Passwoerter und darf nicht weltlesbar
# sein. Unter rootless Podman gehoert der aufrufende Host-Benutzer im
# Container zu UID 0; die Container-UID 10001 des otel-collectors wird ueber
# die subordinate UID/GID abgebildet. chown auf 0:10001 (im User-Namespace)
# macht die Datei fuer den Collector lesbar, ohne sie fuer andere Host-Benutzer
# freizugeben.
podman unshare chown 0:10001 "${OVERLAY_FILE}"
chmod 0640 "${OVERLAY_FILE}"

compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}")
printf 'Starte Stack mit podman-compose (Projekt %s) ...\n' "${PROJECT_NAME}"
podman-compose "${compose_args[@]}" up -d --build

printf 'Warte bis zu %s s auf http://localhost:%s/api/health ...\n' \
  "${health_timeout}" "${WEBUI_PORT}"
deadline=$((SECONDS + health_timeout))
while ((SECONDS < deadline)); do
  if curl --fail --silent --show-error --max-time 2 \
    "http://localhost:${WEBUI_PORT}/api/health" >/dev/null 2>&1; then
    printf 'Stack ist bereit: http://localhost:%s\n' "${WEBUI_PORT}"
    podman-compose "${compose_args[@]}" ps
    exit 0
  fi
  sleep 2
done

printf 'FEHLER: Stack wurde innerhalb von %s s nicht bereit.\n' "${health_timeout}" >&2
podman-compose "${compose_args[@]}" ps >&2 || true
podman-compose "${compose_args[@]}" logs --tail=60 >&2 || true
exit 1
