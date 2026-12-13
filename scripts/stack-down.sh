#!/usr/bin/env bash
# Linting: shellcheck scripts/stack-down.sh
# Testing: scripts/stack-down.sh --help
# Frameworks: shellcheck, podman-compose
#
# Baut den Podman-Compose-Stack sauber ab. Mit --volumes wird zusaetzlich das
# Named Volume calc_pgdata entfernt, damit der naechste Lauf mit einer frischen
# Datenbank startet.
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
readonly PROJECT_NAME="verteilter-taschenrechner"

# 100 % projektlokal und kurz genug fuer AF_UNIX-Sockets (Haupt-Checkout/tmp).
export TMPDIR="${MAIN_ROOT}/tmp"
mkdir -p "${TMPDIR}"

remove_volumes=false
while [[ $# -gt 0 ]]; do
  case "$1" in
    --volumes)
      remove_volumes=true
      ;;
    -h | --help)
      cat <<'USAGE'
Verwendung: scripts/stack-down.sh [--volumes]
USAGE
      exit 0
      ;;
    *)
      printf 'FEHLER: Unbekannte Option: %s\n' "$1" >&2
      exit 2
      ;;
  esac
  shift
done

if [[ -f "${SECRETS_FILE}" ]]; then
  set -a
  # shellcheck source=/dev/null
  source "${SECRETS_FILE}"
  set +a
fi

# Beim Abbau werden keine Zugangsdaten gebraucht, aber podman-compose
# interpoliert die Compose-Datei vollstaendig, bevor es Container entfernt.
# Sind Pflichtvariablen nicht gesetzt (fehlende oder leere
# config/local-secrets.conf), bricht schon `down` mit einem Traceback ab.
# Fehlende Werte werden daher mit neutralen Platzhaltern belegt; bereits
# gesetzte Werte bleiben unveraendert.
if [[ ! -s "${SECRETS_FILE}" ]]; then
  printf 'Hinweis: %s fehlt oder ist leer; nutze neutrale Platzhalter fuer den Abbau.\n' \
    "${SECRETS_FILE}" >&2
fi
set -a
: "${LOOPBACK_BIND:=127.0.0.1}"
: "${WEBUI_PORT:=8080}"
: "${POSTGRES_USER:=stack-down}"
: "${POSTGRES_PASSWORD:=stack-down}"
: "${POSTGRES_DB:=stack-down}"
: "${OTEL_MONITOR_USER:=stack-down}"
: "${OTEL_MONITOR_PASSWORD:=stack-down}"
: "${REDIS_PASSWORD:=stack-down}"
set +a

compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}" down --remove-orphans)
if [[ "${remove_volumes}" == true ]]; then
  compose_args+=(-v)
fi

printf 'Baue Stack ab (Projekt %s) ...\n' "${PROJECT_NAME}"
podman-compose "${compose_args[@]}"
printf 'Stack wurde abgebaut.\n'
