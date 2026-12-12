#!/usr/bin/env bash
# Linting: shellcheck scripts/run-e2e.sh
# Testing: scripts/run-e2e.sh --help
# Frameworks: shellcheck, podman-compose, playwright
#
# Baut den Podman-Compose-Stack auf, fuehrt die Playwright-E2E-Suite auf dem
# Host aus und baut den Stack anschliessend immer wieder ab (auch bei
# Fehlschlag). Die Suite muss auf dem Host laufen, weil der Rust-Container
# kein `npx` bereitstellt und Playwright projektlokal unter
# tests/e2e/node_modules installiert ist; ein Start im cargo-Container wuerde
# daher an fehlendem `npx` scheitern. Der Stack wird ueber stack-up.sh/
# stack-down.sh verwaltet; es werden keine Volumes geloescht.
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
readonly SECRETS_FILE="${GIT_ROOT}/config/local-secrets.conf"
readonly PROJECT_NAME="verteilter-taschenrechner"
readonly HEALTH_TIMEOUT=60

# 100 % projektlokal und kurz genug fuer AF_UNIX-Sockets (Haupt-Checkout/tmp).
export TMPDIR="${MAIN_ROOT}/tmp"
mkdir -p "${TMPDIR}"

usage() {
  cat <<'USAGE'
Verwendung: scripts/run-e2e.sh [--help]

  Baut den Compose-Stack auf, wartet auf /api/health der WebUI (Port aus
  config/local-secrets.conf, Standard 8080), fuehrt die Playwright-E2E-Suite
  auf dem Host aus und baut den Stack anschliessend wieder ab. Der Exit-Code
  der Suite wird weitergegeben.

  Optionen:
    -h, --help    Zeigt diese Hilfe.
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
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
done

TEARDOWN_DONE=false
teardown() {
  local rc=$?
  if [[ "${TEARDOWN_DONE}" == true ]]; then
    return 0
  fi
  TEARDOWN_DONE=true
  trap - EXIT INT TERM
  printf 'Baue Stack ab (Projekt %s) ...\n' "${PROJECT_NAME}"
  "${GIT_ROOT}/scripts/stack-down.sh" || true
  exit "${rc}"
}
trap teardown EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Stack aufbauen: lokale Konfiguration nur erzeugen, wenn sie fehlt.
if [[ -f "${SECRETS_FILE}" ]]; then
  "${GIT_ROOT}/scripts/stack-up.sh"
else
  "${GIT_ROOT}/scripts/stack-up.sh" --init-local-secrets
fi

# Der WebUI-Port steht in der lokalen Konfiguration (stack-up.sh hat sie
# sichergestellt); er wird uebernommen, damit die E2E-Pruefung nicht auf einem
# festen 8080 haengt. Ohne Eintrag bleibt 8080 der Standard.
webui_port="$(sed -n 's/^WEBUI_PORT=//p' "${SECRETS_FILE}" 2>/dev/null | tail -n 1)"
webui_port="${webui_port:-8080}"
HEALTH_URL="http://localhost:${webui_port}/api/health"

# Explizit auf Erreichbarkeit von ${HEALTH_URL} warten.
deadline=$((SECONDS + HEALTH_TIMEOUT))
until curl --fail --silent --show-error --max-time 2 \
  "${HEALTH_URL}" >/dev/null 2>&1; do
  if ((SECONDS >= deadline)); then
    printf 'FEHLER: %s nicht erreichbar.\n' "${HEALTH_URL}" >&2
    exit 1
  fi
  sleep 2
done
printf 'Stack bereit: %s\n' "${HEALTH_URL}"

# Host-Tooling pruefen: Playwright laeuft auf dem Host, nicht im Container.
if ! command -v npm >/dev/null 2>&1; then
  printf 'FEHLER: npm fehlt auf dem Host.\n' >&2
  exit 1
fi

E2E_DIR="${GIT_ROOT}/tests/e2e"
BROWSERS_PATH="${GIT_ROOT}/tmp/playwright-browsers"
mkdir -p "${BROWSERS_PATH}"

# Abhaengigkeiten nur bei Bedarf installieren: tests/e2e/node_modules ist
# gitignored und in frischen Worktrees nicht vorhanden. Da package-lock.json
# ebenfalls gitignored ist, ist `npm install` der erwartete Weg; `npm ci` nur,
# wenn eine Lockdatei vorhanden ist.
if [[ ! -d "${E2E_DIR}/node_modules/@playwright/test" ]]; then
  if [[ -f "${E2E_DIR}/package-lock.json" ]]; then
    (cd "${E2E_DIR}" && npm ci)
  else
    (cd "${E2E_DIR}" && npm install)
  fi
fi

# Browser nur bei Bedarf installieren.
if [[ -z "$(ls -A "${BROWSERS_PATH}" 2>/dev/null)" ]]; then
  (cd "${E2E_DIR}" && PLAYWRIGHT_BROWSERS_PATH="${BROWSERS_PATH}" \
    npx playwright install chromium)
fi

# Playwright-Suite auf dem Host (kein npx im Rust-Container).
cd "${E2E_DIR}"
E2E_BASE_URL="http://localhost:${webui_port}" \
  PLAYWRIGHT_BROWSERS_PATH="${BROWSERS_PATH}" \
  npx playwright test
