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
# stack-down.sh verwaltet: Vor dem Start und nach dem Lauf wird er inklusive
# Volumes abgeraeumt (EXIT-Trap). Mit --keep-up bleibt er nach dem Lauf
# stehen (z. B. zur Fehlersuche).
#
# Parallele Laeufe aus mehreren Worktrees teilen sich Projektname und das
# Volume calc_pgdata; ein flock auf einer Datei im Haupt-Checkout-tmp
# serialisiert sie. Vor der Playwright-Suite wird zusaetzlich gewartet, bis
# der Collector laut /api/health bereit ist.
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
# Die lokalen Secrets gehoeren zum Projekt, nicht zum Worktree: Ein Worktree
# hat keine eigene config/local-secrets.conf (wie in scripts/stack-up.sh).
readonly SECRETS_FILE="${MAIN_ROOT}/config/local-secrets.conf"
readonly COMPOSE_FILE="${GIT_ROOT}/podman-compose.yml"
readonly PROJECT_NAME="verteilter-taschenrechner"
readonly HEALTH_TIMEOUT=60

# 100 % projektlokal und kurz genug fuer AF_UNIX-Sockets (Haupt-Checkout/tmp).
export TMPDIR="${MAIN_ROOT}/tmp"
mkdir -p "${TMPDIR}"
# Gemeinsame Sperre aller Worktrees desselben Repositories.
readonly LOCK_FILE="${TMPDIR}/run-e2e.lock"
# Root der Dev-CA. Sie wird nicht nur fuer die Health-Pruefung gebraucht,
# sondern bis nach der Playwright-Suite (NODE_EXTRA_CA_CERTS) und erst im
# EXIT-Trap geloescht.
ca_file="${TMPDIR}/step-ca-root.crt"

usage() {
  cat <<'USAGE'
Verwendung: scripts/run-e2e.sh [--keep-up] [--help]

  Raeumt den Compose-Stack inklusive Volumes ab, baut ihn auf, wartet auf
  /api/health der WebUI ueber HTTPS (Port aus config/local-secrets.conf,
  Standard 8443) und auf die Collector-Bereitschaft, fuehrt die
  Playwright-E2E-Suite auf dem
  Host aus und baut den Stack anschliessend wieder inklusive Volumes ab. Der
  Exit-Code der Suite wird weitergegeben. Gleichzeitige Laeufe werden ueber
  eine Sperre unter tmp/ verhindert.

  Optionen:
    --keep-up     Laesst Stack und Volumes nach dem Lauf stehen.
    -h, --help    Zeigt diese Hilfe.
USAGE
}

# Laedt die gemeinsame lokale Konfiguration des Haupt-Checkouts und
# exportiert nur die fuer die E2E-Suite relevanten, nicht-leeren Werte.
# Werte werden nie geloggt; E2E_* bleibt optional.
load_e2e_secrets() {
  local key
  if [[ ! -f "${SECRETS_FILE}" ]]; then
    printf 'FEHLER: %s fehlt.\n' "${SECRETS_FILE}" >&2
    exit 1
  fi
  # shellcheck source=/dev/null
  source "${SECRETS_FILE}"
  while IFS= read -r key; do
    case "${key}" in
      RAUTHY_* | OIDC_* | E2E_* | WEBUI_PORT)
        [[ -n "${!key:-}" ]] && export "${key?}"
        ;;
    esac
  done < <(sed -n 's/^\([A-Za-z_][A-Za-z0-9_]*\)=.*/\1/p' "${SECRETS_FILE}")
}

# Im Abnahme-Modus ist ein stiller Skip ein falsches Gruen: fehlt ein Wert fuer
# Login oder Backend-API, bricht der Lauf ab. E2E_* bleibt bewusst optional
# (config/env-template: ein leerer Wert laesst den Test sichtbar skippen).
require_e2e_secrets() {
  local key
  local -a missing=()
  local -a required=(
    RAUTHY_ADMIN_EMAIL
    "RAUTHY_ADMIN_PASSWORD"
    RAUTHY_USER1_EMAIL
    "RAUTHY_USER1_PASSWORD"
    RAUTHY_USER2_EMAIL
    "RAUTHY_USER2_PASSWORD"
    OIDC_ISSUER
    OIDC_CLIENT_ID_BACKEND
    OIDC_CLIENT_SECRET_BACKEND
    OIDC_AUDIENCE_BACKEND
  )
  for key in "${required[@]}"; do
    [[ -n "${!key:-}" ]] || missing+=("${key}")
  done
  if ((${#missing[@]})); then
    printf 'FEHLER: Pflichtwerte fuer die E2E-Abnahme fehlen in %s: %s\n' \
      "${SECRETS_FILE}" "${missing[*]}" >&2
    exit 1
  fi
}

keep_up=false
while [[ $# -gt 0 ]]; do
  case "$1" in
    -h | --help)
      usage
      exit 0
      ;;
    --keep-up)
      keep_up=true
      ;;
    *)
      printf 'FEHLER: Unbekannte Option: %s\n' "$1" >&2
      usage >&2
      exit 2
      ;;
  esac
  shift
done

# Vor dem Aufbau sperren: Projektname und Volume calc_pgdata sind fuer alle
# Worktrees gleich, zwei gleichzeitige Laeufe wuerden sich gegenseitig
# abraeumen. Die Sperre wird beim Prozessende automatisch freigegeben.
if ! command -v flock >/dev/null 2>&1; then
  printf 'FEHLER: flock fehlt; parallele E2E-Laeufe koennen nicht sicher getrennt werden.\n' >&2
  exit 1
fi
exec 9>"${LOCK_FILE}"
if ! flock --nonblock 9; then
  printf 'FEHLER: Es laeuft bereits ein E2E-Lauf (Sperre: %s).\n' "${LOCK_FILE}" >&2
  printf 'Parallele Laeufe teilen Stack und Volume calc_pgdata und wuerden sich zerstoeren.\n' >&2
  printf 'Bitte warten, bis der andere Lauf beendet ist.\n' >&2
  exit 1
fi

TEARDOWN_DONE=false
teardown() {
  local rc=$?
  if [[ "${TEARDOWN_DONE}" == true ]]; then
    return 0
  fi
  TEARDOWN_DONE=true
  trap - EXIT INT TERM
  if [[ -n "${ca_file}" && -e "${ca_file}" ]]; then
    rm -f "${ca_file}" \
      || printf 'WARNUNG: %s konnte nicht geloescht werden.\n' "${ca_file}" >&2
  fi
  if [[ "${keep_up}" == true ]]; then
    printf 'Stack bleibt stehen (--keep-up, Projekt %s).\n' "${PROJECT_NAME}"
    exit "${rc}"
  fi
  printf 'Baue Stack ab (Projekt %s) ...\n' "${PROJECT_NAME}"
  local down_rc=0
  "${GIT_ROOT}/scripts/stack-down.sh" --volumes || down_rc=$?
  if ((down_rc != 0)); then
    printf 'WARNUNG: Abbau des Stacks fehlgeschlagen (Exit %s); Stack ggf. manuell abraeumen mit scripts/stack-down.sh --volumes.\n' \
      "${down_rc}" >&2
  fi
  exit "${rc}"
}
trap teardown EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Vor dem Start altes Stack-Material inklusive Volumes abraeumen, damit der
# Lauf reproduzierbar mit einer frischen Datenbank beginnt. Ein leeres System
# ist kein Fehler.
printf 'Raeume alten Stack ab (Projekt %s) ...\n' "${PROJECT_NAME}"
"${GIT_ROOT}/scripts/stack-down.sh" --volumes || true

# Stack aufbauen: lokale Konfiguration nur erzeugen, wenn sie fehlt.
if [[ -f "${SECRETS_FILE}" ]]; then
  "${GIT_ROOT}/scripts/stack-up.sh"
else
  # Ohne Port kann stack-up.sh keine Konfiguration erzeugen. Ist der Port
  # nicht exportiert und aus OIDC_ISSUER nicht ableitbar, gilt der
  # dokumentierte Stack-Standard 8443.
  if [[ -z "${WEBUI_PORT:-}" && -z "${OIDC_ISSUER:-}" ]]; then
    WEBUI_PORT=8443
  fi
  "${GIT_ROOT}/scripts/stack-up.sh" --init-local-secrets
fi

# Nach stack-up: es kann fehlende Werte (z. B. Testnutzer-Passwoerter)
# ergaenzt haben. Erst laden, dann Pflichtwerte pruefen.
load_e2e_secrets
require_e2e_secrets

# Der WebUI-Port steht in der lokalen Konfiguration (stack-up.sh hat sie
# sichergestellt); er wird uebernommen, damit die E2E-Pruefung nicht auf einem
# festen Port haengt. Ohne Eintrag bleibt 8443 der Standard (TLS seit M11).
webui_port="$(sed -n 's/^WEBUI_PORT=//p' "${SECRETS_FILE}" 2>/dev/null | tail -n 1)"
webui_port="${webui_port:-8443}"
BASE_URL="https://localhost:${webui_port}"
HEALTH_URL="${BASE_URL}/api/health"

# Seit M11 terminiert nginx TLS mit einem Leaf der Dev-CA step-ca. Den Root
# holen wir wie stack-up.sh aus dem step-ca-Container; ohne ihn schlaegt jeder
# curl-Versuch fehl. `--insecure` waere ein blinder Fleck und bleibt bewusst
# ungenutzt. Die Datei bleibt bis nach der Playwright-Suite liegen: tls.spec.ts
# prueft die TLS-Kette strikt per APIRequestContext und braucht sie als
# NODE_EXTRA_CA_CERTS.
compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}")
rm -f "${ca_file}"
podman-compose "${compose_args[@]}" exec -T step-ca \
  cat /home/step/certs/root_ca.crt >"${ca_file}" 2>/dev/null || true
if [[ ! -s "${ca_file}" ]]; then
  printf 'FEHLER: step-ca-Root konnte nicht gelesen werden (%s).\n' "${ca_file}" >&2
  exit 1
fi

# Auf Erreichbarkeit von ${HEALTH_URL} UND Collector-Bereitschaft warten: ein
# erreichbarer Stack mit collector_healthy=false wuerde die E2E-Suite ohne
# Telemetriesignale starten. Der Endpunkt liefert das JSON auch bei degraded
# (HTTP 200, solange DB und MQ stehen), deshalb wird der Rumpf ausgewertet.
deadline=$((SECONDS + HEALTH_TIMEOUT))
collector_ready=false
health_body=""
while ((SECONDS < deadline)); do
  if health_body="$(curl --fail --silent --show-error --max-time 2 \
    --cacert "${ca_file}" "${HEALTH_URL}" 2>/dev/null)" \
    && [[ "${health_body}" == *'"collector_healthy":true'* ]]; then
    collector_ready=true
    break
  fi
  sleep 2
done
if [[ "${collector_ready}" != true ]]; then
  printf 'FEHLER: Collector innerhalb von %s s nicht bereit (%s).\n' \
    "${HEALTH_TIMEOUT}" "${HEALTH_URL}" >&2
  printf 'Letzte Health-Antwort: %s\n' "${health_body:-keine}" >&2
  exit 1
fi
printf 'Stack bereit: %s (Collector gesund)\n' "${HEALTH_URL}"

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

# Playwright-Suite auf dem Host (kein npx im Rust-Container). Die step-ca-Root
# wird als NODE_EXTRA_CA_CERTS mitgegeben, damit tls.spec.ts die TLS-Kette
# strikt pruefen kann; der EXIT-Trap loescht sie danach.
cd "${E2E_DIR}"
E2E_BASE_URL="${BASE_URL}" \
  NODE_EXTRA_CA_CERTS="${ca_file}" \
  PLAYWRIGHT_BROWSERS_PATH="${BROWSERS_PATH}" \
  npx playwright test
