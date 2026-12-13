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

# Baseline des Projektbestands:
#   19x MD013 in CHANGELOG.md, 2x (MD009, MD031) in docs/SPECS.md
#   = dokumentierte Gate-Baseline von 21
#   + 1x MD013 in AGENTS.md (vorbestehend, ausserhalb der Gate-Baseline)
BASELINE=22

GIT_ROOT="$(git rev-parse --show-toplevel)"
cd "${GIT_ROOT}"

if ! command -v markdownlint >/dev/null 2>&1; then
  printf 'FEHLER: markdownlint fehlt (markdownlint-cli installieren).\n' >&2
  exit 1
fi

files=()
while IFS= read -r -d '' file; do
  case "${file}" in
    backlog/* | .agents/*) continue ;;
  esac
  files+=("${file}")
done < <(git ls-files -z -- '*.md')

if [ "${#files[@]}" -eq 0 ]; then
  printf 'Keine Markdown-Dateien gefunden.\n'
  exit 0
fi

log="$(mktemp)"
trap 'rm -f "${log}"' EXIT

status=0
markdownlint "${files[@]}" >"${log}" 2>&1 || status=$?
cat "${log}"

if [ "${status}" -gt 1 ]; then
  printf 'FEHLER: markdownlint ist mit Status %s abgebrochen.\n' "${status}" >&2
  exit 1
fi

findings="$(grep -c ' error ' "${log}" || true)"
if [ "${findings}" -gt "${BASELINE}" ]; then
  printf 'FEHLER: markdownlint %s Befunde, Baseline ist %s.\n' \
    "${findings}" "${BASELINE}" >&2
  exit 1
fi

printf 'markdownlint: %s Befunde (Baseline %s).\n' "${findings}" "${BASELINE}"
