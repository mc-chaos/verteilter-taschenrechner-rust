#!/usr/bin/env bash
# Linting: shellcheck scripts/check-markdownlint.sh
# Testing: scripts/check-markdownlint.sh
# Frameworks: markdownlint-cli, git, bash
#
# Prueft alle versionierten Markdown-Dateien gegen die dokumentierte
# Baseline. backlog/ ist ausgenommen (die Backlog-CLI erzeugt diese Dateien
# selbst), .agents/ ebenfalls (vendorte Fremddateien). Der Zaehler ist eine
# Obergrenze: neue Befunde lassen den Lauf fehlschlagen, behobene sind erlaubt.
set -euo pipefail

# Baseline des Projektbestands: 0 Befunde.
#   Alle vormaligen Befunde (MD013 in CHANGELOG.md/AGENTS.md,
#   MD009/MD031 in docs/SPECS.md) sind behoben. Der Zaehler bleibt
#   eine Obergrenze: Jeder neue Befund laesst den Lauf fehlschlagen.
BASELINE=0

GIT_ROOT="$(git rev-parse --show-toplevel)"
cd "${GIT_ROOT}"

if ! command -v markdownlint >/dev/null 2>&1; then
  printf 'FEHLER: markdownlint fehlt (markdownlint-cli installieren).\n' >&2
  exit 1
fi

# Tempbasis ist die Git-Wurzel (SPECS: alle temporaeren Daten bleiben unter der
# Git-Wurzel), nie das System-Temp.
mkdir -p "${GIT_ROOT}/tmp"
work="$(mktemp -d "${GIT_ROOT}/tmp/markdownlint.XXXXXX")"
trap 'rm -rf "${work}"' EXIT
list="${work}/files"
log="${work}/markdownlint.log"

# Der Exit-Status von git ls-files darf nicht in einer Prozess-Substitution
# verschwinden: erst in eine Datei schreiben, dann auswerten.
if ! git ls-files -z -- '*.md' >"${list}"; then
  printf 'FEHLER: git ls-files ist fehlgeschlagen.\n' >&2
  exit 1
fi

files=()
while IFS= read -r -d '' file; do
  case "${file}" in
    backlog/* | .agents/*) continue ;;
  esac
  files+=("${file}")
done <"${list}"

if [ "${#files[@]}" -eq 0 ]; then
  printf 'FEHLER: keine Markdown-Dateien gefunden (git ls-files leer).\n' >&2
  exit 1
fi

status=0
markdownlint "${files[@]}" >"${log}" 2>&1 || status=$?
cat "${log}"

if [ "${status}" -gt 1 ]; then
  printf 'FEHLER: markdownlint ist mit Status %s abgebrochen.\n' "${status}" >&2
  exit 1
fi

# Regel-IDs der Ausgabe zaehlen (z. B. "MD013/line-length"), nicht das Wort
# "error": Das Format ist damit unabhaengiger von der Ausgabeversion.
findings="$(grep -cE 'MD[0-9]{3}/' "${log}" || true)"
if [ "${status}" -eq 1 ] && [ "${findings}" -eq 0 ]; then
  printf 'FEHLER: markdownlint meldete Status 1, aber keine Befunde wurden erkannt.\n' >&2
  exit 1
fi

if [ "${findings}" -gt "${BASELINE}" ]; then
  printf 'FEHLER: markdownlint %s Befunde, Baseline ist %s.\n' \
    "${findings}" "${BASELINE}" >&2
  exit 1
fi

printf 'markdownlint: %s Befunde (Baseline %s).\n' "${findings}" "${BASELINE}"
