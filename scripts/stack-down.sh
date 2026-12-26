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
# Die lokalen Secrets gehoeren zum Projekt, nicht zum Worktree: Ein Worktree
# hat keine eigene config/local-secrets.conf. MAIN_ROOT ist die Git-Wurzel des
# gemeinsamen Repositories (im Haupt-Checkout identisch mit GIT_ROOT), wie in
# stack-up.sh/run-e2e.sh/run-robot.sh.
readonly SECRETS_FILE="${MAIN_ROOT}/config/local-secrets.conf"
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
: "${WEBUI_PORT:=8140}"
: "${POSTGRES_USER:=stack-down}"
: "${POSTGRES_PASSWORD:=stack-down}"
: "${POSTGRES_DB:=stack-down}"
: "${OTEL_MONITOR_USER:=stack-down}"
: "${OTEL_MONITOR_PASSWORD:=stack-down}"
: "${REDIS_PASSWORD:=stack-down}"
: "${REDIS_PASSWORD_FRONTEND:=stack-down}"
: "${REDIS_PASSWORD_BACKEND:=stack-down}"
# M11: OIDC, Dev-CA und DB-Rollen; nur zur Interpolation beim Abbau.
: "${OIDC_ISSUER:=https://stack-down.invalid/auth/v1/}"
: "${RAUTHY_PUB_URL:=https://stack-down.invalid/auth/v1/}"
: "${RAUTHY_INTERNAL_URL:=https://stack-down.invalid}"
: "${OIDC_AUDIENCE_FRONTEND:=stack-down}"
: "${OIDC_AUDIENCE_BACKEND:=stack-down}"
: "${OIDC_AUDIENCE_COLLECTOR:=stack-down}"
: "${OIDC_CLIENT_ID_BFF:=stack-down}"
: "${OIDC_CLIENT_SECRET_BFF:=stack-down}"
: "${OIDC_CLIENT_ID_BACKEND:=stack-down}"
: "${OIDC_CLIENT_SECRET_BACKEND:=stack-down}"
: "${OIDC_COLLECTOR_CLIENT_ID:=stack-down}"
: "${OIDC_COLLECTOR_CLIENT_SECRET:=stack-down}"
: "${SESSION_SECRET:=stack-down}"
: "${STEP_CA_URL:=https://stack-down.invalid}"
: "${STEP_CA_PROVISIONER:=stack-down}"
: "${STEP_CA_PASSWORD:=stack-down}"
: "${DB_MIGRATOR_USER:=stack-down}"
: "${DB_MIGRATOR_PASSWORD:=stack-down}"
: "${DB_FRONTEND_USER:=stack-down}"
: "${DB_FRONTEND_PASSWORD:=stack-down}"
: "${DB_BACKEND_USER:=stack-down}"
: "${DB_BACKEND_PASSWORD:=stack-down}"
# Rauthy 0.38: Verschluesselungsschluessel, Hiqlite-Cluster und WebAuthn-Origin.
# Nur zur Interpolation beim Abbau. ENC_KEYS traegt ein gueltiges Format
# (<id>/<32-Byte-Base64>) wie in config/env-template und Rauthy erwartet.
: "${ENC_KEYS:=stackdown/YWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWFhYWE=}"
: "${ENC_KEY_ACTIVE:=stackdown}"
: "${HQL_SECRET_RAFT:=stack-down}"
: "${HQL_SECRET_API:=stack-down}"
: "${HQL_NODE_ID:=1}"
: "${RP_ID:=localhost}"
: "${RP_ORIGIN:=https://localhost:8140}"
# Rauthy-Bootstrap: stack-down leitet die Werte nicht ab, sondern belegt sie
# nur fuer die Interpolation der Compose-Datei.
: "${BOOTSTRAP_API_KEY:=stack-down}"
: "${BOOTSTRAP_API_KEY_SECRET:=stack-down}"
set +a

compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}" down --remove-orphans)
if [[ "${remove_volumes}" == true ]]; then
  compose_args+=(-v)
fi

printf 'Baue Stack ab (Projekt %s) ...\n' "${PROJECT_NAME}"
podman-compose "${compose_args[@]}"
printf 'Stack wurde abgebaut.\n'
