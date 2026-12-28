#!/usr/bin/env bash
# Linting: shellcheck scripts/run-robot.sh
# Testing: scripts/run-robot.sh --help
# Frameworks: shellcheck, podman-compose, robotframework, robotframework-browser
#
# Baut den Podman-Compose-Stack auf, fuehrt die Robot-Framework-Akzeptanzsuite
# (Auth) auf dem Host aus und baut den Stack anschliessend immer wieder ab
# (auch bei Fehlschlag). Die Suite muss auf dem Host laufen, weil
# robotframework-browser einen echten Browser steuert; ein Start im
# Rust-Container wuerde an fehlendem Browser/Node scheitern.
#
# Pflicht auf dem Host: python3 mit venv-Modul (python3-venv) und Node.js
# >= 18. robotframework-browser verlangt Node >= 18 (Playwright-Anforderung,
# aeltere Node-Versionen brechen `rfbrowser init`); der Lauf prueft das und
# bricht vor dem Start ab. python3 und node/npm stellt der Host bereit, die
# Python-Pakete werden projektlokal in tmp/robot-venv installiert (kein
# globales pip/npm).
#
# Der Stack wird ueber stack-up.sh/stack-down.sh verwaltet: Vor dem Start und
# nach dem Lauf wird er inklusive Volumes abgeraeumt (EXIT-Trap). Mit
# --keep-up bleibt er nach dem Lauf stehen (z. B. zur Fehlersuche).
#
# Der Stack-Aufbau laeuft mit stack-up.sh --bootstrap: Auf einer frischen
# Datenbank (CI) legt erst der Rauthy-Bootstrap Rollen, Nutzer und OIDC-Clients
# an; die Robot-Suite seedet nicht mehr selbst.
#
# Parallele Laeufe aus mehreren Worktrees teilen sich Projektname und das
# Volume calc_pgdata; ein flock auf derselben Sperrdatei wie run-e2e.sh
# (tmp/run-e2e.lock) serialisiert sie. Python-Venv und Browser liegen
# projektlokal unter tmp/, die Robot-Ausgaben unter reports/robot (gitignored).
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
# Gemeinsame Sperre aller Worktrees desselben Repositories. Bewusst dieselbe
# Datei wie run-e2e.sh: Beide teilen sich Projektname und das Volume
# calc_pgdata; zwei gleichzeitige Laeufe wuerden sich gegenseitig abraeumen.
readonly LOCK_FILE="${TMPDIR}/run-e2e.lock"
# Root der Dev-CA. Sie wird bis nach der Robot-Suite gebraucht (ROBOT_CA_CERT)
# und erst im EXIT-Trap geloescht.
ca_file="${TMPDIR}/robot-step-ca-root.crt"
# Exit-Code der Robot-Suite; 0 solange die Suite nicht gelaufen ist. Der
# EXIT-Trap (teardown) nutzt ihn, um bei einem Fehlschlag vor dem Abbau die
# Container-Logs zu sichern und den Suite-Exitcode nicht zu verdecken.
robot_rc=0

usage() {
  cat <<'USAGE'
Verwendung: scripts/run-robot.sh [--keep-up] [--help]

  Raeumt den Compose-Stack inklusive Volumes ab, baut ihn auf, wartet auf
  /api/health der WebUI ueber HTTPS (Port aus config/local-secrets.conf,
  Standard 8140), installiert die Robot-Abhaengigkeiten projektlokal und
  fuehrt die Auth-Akzeptanzsuite unter tests/robot auf dem Host aus. Der
  Stack wird anschliessend wieder inklusive Volumes abgebaut; der Exit-Code
  der Suite wird weitergegeben. Gleichzeitige Laeufe werden ueber eine
  gemeinsame Sperre unter tmp/ verhindert.

  Optionen:
    --keep-up     Laesst Stack und Volumes nach dem Lauf stehen.
    -h, --help    Zeigt diese Hilfe.
USAGE
}

# Laedt die gemeinsame lokale Konfiguration des Haupt-Checkouts und exportiert
# nur die fuer die Auth-Suite relevanten, nicht-leeren RAUTHY-Werte (user1/
# user2; admin wird von der Suite nicht genutzt). Alle uebrigen Schluessel
# werden nicht exportiert; Werte werden nie geloggt.
load_robot_secrets() {
  local key
  if [[ ! -f "${SECRETS_FILE}" ]]; then
    printf 'FEHLER: %s fehlt.\n' "${SECRETS_FILE}" >&2
    exit 1
  fi
  # shellcheck source=/dev/null
  source "${SECRETS_FILE}"
  for key in \
    RAUTHY_USER1_EMAIL RAUTHY_USER1_PASSWORD \
    RAUTHY_USER2_EMAIL RAUTHY_USER2_PASSWORD; do
    [[ -n "${!key:-}" ]] && export "${key?}"
  done
}

# Im Abnahme-Modus ist ein stiller Skip ein falsches Gruen: fehlt ein Wert fuer
# die Anmeldung, bricht der Lauf ab. Die Suite prueft nur den Auth-Fluss von
# user1/user2; Backend-Client-Tokens und Admin-Zugang werden nicht gebraucht.
require_robot_secrets() {
  local key
  local -a missing=()
  local -a required=(
    RAUTHY_USER1_EMAIL
    RAUTHY_USER1_PASSWORD
    RAUTHY_USER2_EMAIL
    RAUTHY_USER2_PASSWORD
  )
  for key in "${required[@]}"; do
    [[ -n "${!key:-}" ]] || missing+=("${key}")
  done
  if ((${#missing[@]})); then
    printf 'FEHLER: Pflichtwerte fuer die Robot-Abnahme fehlen in %s: %s\n' \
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
  printf 'FEHLER: flock fehlt; parallele Robot-Laeufe koennen nicht sicher getrennt werden.\n' >&2
  exit 1
fi
exec 9>"${LOCK_FILE}"
if ! flock --nonblock 9; then
  printf 'FEHLER: Es laeuft bereits ein E2E-/Robot-Lauf (Sperre: %s).\n' "${LOCK_FILE}" >&2
  printf 'Parallele Laeufe teilen Stack und Volume calc_pgdata und wuerden sich zerstoeren.\n' >&2
  printf 'Bitte warten, bis der andere Lauf beendet ist.\n' >&2
  exit 1
fi

# Sichert bei einem fehlgeschlagenen Robot-Lauf die Logs der kritischen
# Container in eine Datei unter reports/robot und gibt sie zusaetzlich auf
# stderr aus. Der Aufruf laeuft VOR dem stack-down (siehe teardown), damit die
# Container noch vorhanden sind. Fehlertolerant: Fehlende Container oder
# Compose-Fehler aendern weder den Exit-Code der Suite noch den Abbau ab. Es
# werden keine Secrets ausgegeben (keine env-/Config-Ausgabe).
dump_stack_logs() {
  local log_file
  local -a services=(frontend backend rauthy webui db mq otel-collector)
  local svc
  log_file="${ROBOT_REPORTS}/stack-logs-$(date +%Y%m%d-%H%M%S).txt"
  mkdir -p "${ROBOT_REPORTS}" || true
  printf 'Robot-Lauf fehlgeschlagen; sichere Container-Logs nach %s ...\n' \
    "${log_file}" >&2
  {
    printf '=== Stack-Logs (Projekt %s) ===\n' "${PROJECT_NAME}"
    for svc in "${services[@]}"; do
      printf '\n--- %s ---\n' "${svc}"
      # podman-compose interpoliert die Compose-Datei strikt; die Pflichtwerte
      # muessen in der Umgebung stehen. Der Aufruf laeuft deshalb in einer
      # Subshell mit `set -a` (wie der step-ca-Fetch), damit die Secrets nicht
      # dauerhaft exportiert werden. BOOTSTRAP_API_KEY/_SECRET stehen nicht in
      # der Secrets-Datei und werden als neutrale Platzhalter mitgegeben. Fehlt
      # der Container oder schlaegt die Interpolation fehl, wird nur ein
      # Hinweis ausgegeben.
      (
        set -a
        # shellcheck source=/dev/null
        source "${SECRETS_FILE}"
        env BOOTSTRAP_API_KEY=exec-placeholder \
          BOOTSTRAP_API_KEY_SECRET=exec-placeholder \
          podman-compose "${compose_args[@]}" logs --no-color --tail=100 "${svc}"
      ) || printf '(Logs fuer %s nicht verfuegbar)\n' "${svc}"
    done
  } >"${log_file}" 2>&1 || true
  cat "${log_file}" >&2 || true
  printf 'Container-Logs gespeichert unter %s\n' "${log_file}" >&2
}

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
  # Bei einem fehlgeschlagenen Robot-Lauf vor dem Abbau die Container-Logs
  # sichern. robot_rc ueberschreibt den 0-Exit der letzten Skriptzeile
  # (`... || robot_rc=$?`), damit der Suite-Exitcode erhalten bleibt; der
  # Log-Dump selbst ist fehlertolerant und aendert den Code nicht.
  if ((robot_rc != 0)); then
    rc=${robot_rc}
    dump_stack_logs || true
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

# Stack aufbauen: lokale Konfiguration nur erzeugen, wenn sie fehlt. Ohne
# Port kann stack-up.sh keine Konfiguration erzeugen; der dokumentierte
# Stack-Standard ist 8140. --bootstrap laesst stack-up.sh nach dem Rauthy-Start
# scripts/rauthy-bootstrap.sh --via-compose ausfuehren (Rollen, Nutzer,
# OIDC-Clients), damit auch eine frische Datenbank ohne ADMIN_SUB funktioniert.
if [[ -f "${SECRETS_FILE}" ]]; then
  "${GIT_ROOT}/scripts/stack-up.sh" --bootstrap
else
  if [[ -z "${WEBUI_PORT:-}" ]]; then
    WEBUI_PORT=8140
    export WEBUI_PORT
  fi
  "${GIT_ROOT}/scripts/stack-up.sh" --init-local-secrets --bootstrap
fi

# Nach stack-up: Es kann fehlende Werte (z. B. Testnutzer-Passwoerter)
# ergaenzt haben. Erst laden, dann Pflichtwerte pruefen.
load_robot_secrets
require_robot_secrets

# Der WebUI-Port steht in der lokalen Konfiguration (stack-up.sh hat sie
# sichergestellt); er wird uebernommen, damit die Pruefung nicht auf einem
# festen Port haengt. Ohne Eintrag bleibt 8140 der Standard.
webui_port="$(sed -n 's/^WEBUI_PORT=//p' "${SECRETS_FILE}" 2>/dev/null | tail -n 1)"
webui_port="${webui_port:-8140}"
ROBOT_BASE_URL="https://localhost:${webui_port}"
export ROBOT_BASE_URL
HEALTH_URL="${ROBOT_BASE_URL}/api/health"

# Seit M11 terminiert nginx TLS mit einem Leaf der Dev-CA step-ca. Den Root
# holen wir wie stack-up.sh aus dem step-ca-Container; ohne ihn schlaegt jeder
# curl-Versuch und die Suite (ROBOT_CA_CERT) fehl. `--insecure` waere ein
# blinder Fleck und bleibt bewusst ungenutzt.
compose_args=(-f "${COMPOSE_FILE}" -p "${PROJECT_NAME}")
rm -f "${ca_file}"
# podman-compose interpoliert die gesamte Compose-Datei bei jedem Aufruf
# strikt (auch `exec`): ENC_KEYS, RP_* usw. muessen in der Umgebung stehen.
# Der fetch laeuft deshalb in einer Subshell mit `set -a`, damit die uebrigen
# Secrets nicht dauerhaft exportiert (und so an die Robot-Suite vererbt) werden.
(
  set -a
  # shellcheck source=/dev/null
  source "${SECRETS_FILE}"
  # BOOTSTRAP_API_KEY/_SECRET leitet stack-up.sh zur Laufzeit aus
  # RAUTHY_BOOTSTRAP_API_KEY ab und stehen nicht in der Secrets-Datei. Der
  # `exec`-Aufruf braucht sie nicht; neutrale Platzhalter genuegen, damit
  # podman-compose die Compose-Datei strikt interpolieren kann (wie die
  # Platzhalter in stack-down.sh).
  export BOOTSTRAP_API_KEY=exec-placeholder
  export BOOTSTRAP_API_KEY_SECRET=exec-placeholder
  podman-compose "${compose_args[@]}" exec -T step-ca \
    cat /home/step/certs/root_ca.crt
) >"${ca_file}" 2>/dev/null || true
if [[ ! -s "${ca_file}" ]]; then
  printf 'FEHLER: step-ca-Root konnte nicht gelesen werden (%s).\n' "${ca_file}" >&2
  exit 1
fi
ROBOT_CA_CERT="${ca_file}"
export ROBOT_CA_CERT

# stack-up.sh wartet bereits bis zu 90 s auf /api/health; hier genuegt eine
# kurze Verifikation ueber HTTPS gegen denselben Endpunkt.
printf 'Warte bis zu %s s auf %s ...\n' "${HEALTH_TIMEOUT}" "${HEALTH_URL}"
deadline=$((SECONDS + HEALTH_TIMEOUT))
health_ok=false
while ((SECONDS < deadline)); do
  if curl --fail --silent --show-error --max-time 2 \
    --cacert "${ca_file}" "${HEALTH_URL}" >/dev/null 2>&1; then
    health_ok=true
    break
  fi
  sleep 2
done
if [[ "${health_ok}" != true ]]; then
  printf 'FEHLER: Stack wurde innerhalb von %s s nicht erreichbar (%s).\n' \
    "${HEALTH_TIMEOUT}" "${HEALTH_URL}" >&2
  exit 1
fi
printf 'Stack bereit: %s\n' "${ROBOT_BASE_URL}"

# Host-Tooling pruefen: robotframework-browser braucht Node >= 18.
if ! command -v node >/dev/null 2>&1; then
  printf 'FEHLER: node fehlt auf dem Host (robotframework-browser braucht Node >= 18).\n' >&2
  exit 1
fi
node_major="$(node --version 2>/dev/null | sed -nE 's/^v([0-9]+).*/\1/p')"
if [[ -z "${node_major}" ]] || ((node_major < 18)); then
  printf 'FEHLER: robotframework-browser braucht Node >= 18 (gefunden: %s).\n' \
    "$(node --version 2>/dev/null || printf 'unbekannt')" >&2
  exit 1
fi

# Python-Venv projektlokal; nur anlegen/installieren, wenn `robot` oder die
# Browser-Library fehlt. Kein globales pip.
ROBOT_VENV="${GIT_ROOT}/tmp/robot-venv"
ROBOT_TESTS="${GIT_ROOT}/tests/robot"
ROBOT_REPORTS="${GIT_ROOT}/reports/robot"
if ! command -v python3 >/dev/null 2>&1; then
  printf 'FEHLER: python3 fehlt auf dem Host.\n' >&2
  exit 1
fi
if ! python3 -c 'import ensurepip' >/dev/null 2>&1; then
  printf 'FEHLER: python3-venv fehlt (Modul ensurepip nicht importierbar); python3 -m venv schlaegt fehl.\n' >&2
  exit 1
fi
if [[ ! -x "${ROBOT_VENV}/bin/robot" ]] || [[ ! -x "${ROBOT_VENV}/bin/rfbrowser" ]]; then
  python3 -m venv "${ROBOT_VENV}"
  "${ROBOT_VENV}/bin/pip" install --disable-pip-version-check \
    -r "${ROBOT_TESTS}/requirements.txt"
fi

# Browser projektlokal; Initialisierung nur, wenn das Verzeichnis leer ist.
BROWSERS_PATH="${GIT_ROOT}/tmp/robot-browsers"
mkdir -p "${BROWSERS_PATH}"
export PLAYWRIGHT_BROWSERS_PATH="${BROWSERS_PATH}"
if [[ -z "$(ls -A "${BROWSERS_PATH}" 2>/dev/null)" ]]; then
  "${ROBOT_VENV}/bin/rfbrowser" init chromium
fi

# Robot-Suite auf dem Host. Die step-ca-Root wird als ROBOT_CA_CERT mitgegeben,
# damit die Suite die TLS-Kette strikt pruefen kann; der EXIT-Trap loescht sie
# danach. Der Exit-Code der Suite wird in robot_rc gehalten; der EXIT-Trap
# (teardown) sichert bei einem Fehlschlag vor dem stack-down die Container-Logs
# (dump_stack_logs) und gibt robot_rc als Exit-Code zurueck.
mkdir -p "${ROBOT_REPORTS}"
printf 'Starte Robot-Akzeptanztests gegen %s ...\n' "${ROBOT_BASE_URL}"
"${ROBOT_VENV}/bin/robot" --outputdir "${ROBOT_REPORTS}" "${ROBOT_TESTS}" || robot_rc=$?
