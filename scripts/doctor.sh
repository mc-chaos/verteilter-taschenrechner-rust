#!/usr/bin/env bash
# Linting: shellcheck scripts/doctor.sh
# Testing: scripts/doctor.sh
# Frameworks: shellcheck, yamllint, bats, podman, podman-compose
#
# Prueft die lokale Projektbasis: Git-Wurzel, Hooks (core.hooksPath,
# Symlink-/Wrapper-Ziel, Ausfuehrbarkeit), Backlog, Konfiguration,
# Rust-Toolchain ueber den gepinnten Container und verfuegbare Werkzeuge.
# Exit 1 gibt es nur bei echten Fehlern; fehlende optionale Werkzeuge sind
# eine Warnung.
set -euo pipefail

GIT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "${GIT_ROOT}" ]; then
  printf 'FEHLER: doctor.sh muss innerhalb eines Git-Repositories laufen.\n' >&2
  exit 1
fi

failures=0
warnings=0

section() { printf '\n== %s ==\n' "$*"; }
ok() { printf '  [OK]    %s\n' "$*"; }
warn() { printf '  [WARN]  %s\n' "$*"; warnings=$((warnings + 1)); }
bad() { printf '  [FAIL]  %s\n' "$*" >&2; failures=$((failures + 1)); }

# Fuehrt ein beratendes Pruefskript aus und uebersetzt seine Zeilen
# "[prefix] WARN|OK|SKIP|INFO text" in die doctor-Zaehler. Der Exitcode des
# Skripts zaehlt nicht - diese Pruefungen sind Hinweise, keine Gates.
advisory() {
  local label="$1" script="$2" output line kind rest
  if [ ! -f "${GIT_ROOT}/${script}" ]; then
    warn "${label}: ${script} fehlt"
    return 0
  fi
  output="$(bash "${GIT_ROOT}/${script}" 2>&1 || true)"
  if [ -z "$output" ]; then
    warn "${label}: keine Ausgabe"
    return 0
  fi
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    if [[ "$line" =~ ^\[[^]]+\]\ (WARN|OK|SKIP|INFO)\ (.*)$ ]]; then
      kind="${BASH_REMATCH[1]}"
      rest="${BASH_REMATCH[2]}"
      case "$kind" in
        WARN) warn "${label}: ${rest}" ;;
        OK) ok "${label}: ${rest}" ;;
        SKIP | INFO) ok "${label}: ${rest}" ;;
      esac
    else
      warn "${label}: ${line}"
    fi
  done <<< "$output"
}

section "Git & Projektwurzel"
if git -C "${GIT_ROOT}" rev-parse --git-dir >/dev/null 2>&1; then
  ok "Git-Projektwurzel: ${GIT_ROOT}"
else
  bad "Git-Projektwurzel nicht gefunden."
fi

section "Projektkonfiguration"
for file in .gitignore .editorconfig .yamllint opencode.jsonc config/env-template; do
  if [ -f "${GIT_ROOT}/${file}" ]; then
    ok "${file}"
  else
    bad "${file} fehlt."
  fi
done

section "Git-Hooks (Autohook)"
# core.hooksPath hat Vorrang; sonst gilt das gemeinsame Git-Hook-Verzeichnis
# (worktree-faehig via --git-common-dir).
common_dir="$(git -C "${GIT_ROOT}" rev-parse --git-common-dir)"
case "${common_dir}" in
  /*) hooks_dir="${common_dir}/hooks" ;;
  *) hooks_dir="${GIT_ROOT}/${common_dir}/hooks" ;;
esac
configured="$(git -C "${GIT_ROOT}" config --get core.hooksPath 2>/dev/null || true)"
if [ -n "${configured}" ]; then
  ok "core.hooksPath gesetzt (${configured})"
fi

for hook in pre-push commit-msg pre-commit; do
  target="${hooks_dir}/${hook}"
  if [ -L "${target}" ]; then
    link="$(readlink "${target}")"
    if [ "$(basename "${link}")" = "autohook.sh" ]; then
      ok "Hook aktiv: ${hook} -> autohook.sh"
    else
      bad "Hook ${hook} verweist nicht auf autohook.sh (-> ${link})."
    fi
  elif [ -f "${target}" ] && grep -q "Autohook wrapper" "${target}" 2>/dev/null; then
    ok "Hook aktiv: ${hook} (Autohook-Wrapper)."
  elif [ -f "${target}" ]; then
    bad "Hook ${hook} ist kein Autohook-Wrapper."
  else
    bad "Hook fehlt: ${hook} (bash .githooks/autohook.sh install)."
  fi
done

# Ausfuehrbarkeit aller versionierten Hook-Skripte.
not_exec=0
if [ -d "${GIT_ROOT}/.githooks/hooks" ]; then
  while IFS= read -r -d '' script; do
    if [ ! -x "${script}" ]; then
      bad "Hook-Skript nicht ausfuehrbar: ${script#"${GIT_ROOT}"/}"
      not_exec=1
    fi
  done < <(find "${GIT_ROOT}/.githooks/hooks" -type f -print0)
  [ "${not_exec}" -eq 0 ] && ok "alle Hook-Skripte ausfuehrbar"
fi
if [ -x "${GIT_ROOT}/.githooks/autohook.sh" ]; then
  ok ".githooks/autohook.sh ist ausfuehrbar."
else
  bad ".githooks/autohook.sh ist nicht ausfuehrbar."
fi

section "Backlog"
if [ -d "${GIT_ROOT}/backlog" ]; then
  task_count="$(find "${GIT_ROOT}/backlog/tasks" -maxdepth 1 -type f -name '*.md' 2>/dev/null | wc -l | tr -d ' ')"
  ok "backlog/ initialisiert (${task_count} Task-Dateien)."
else
  bad "backlog/ fehlt (backlog init ausfuehren)."
fi

section "skills-lock.json"
if [ -f "${GIT_ROOT}/skills-lock.json" ]; then
  if command -v jq >/dev/null 2>&1 && jq empty "${GIT_ROOT}/skills-lock.json" >/dev/null 2>&1; then
    ok "skills-lock.json gueltig (jq)."
  elif command -v python3 >/dev/null 2>&1 && python3 -m json.tool "${GIT_ROOT}/skills-lock.json" >/dev/null 2>&1; then
    ok "skills-lock.json gueltig (python3)."
  else
    bad "skills-lock.json ungueltig."
  fi
else
  bad "skills-lock.json fehlt."
fi

section "Skill-Review"
advisory "Skill-Review" scripts/skills-review-check.sh

section "Rust-Toolchain (gepinnter Container)"
if [ -x "${GIT_ROOT}/scripts/cargo.sh" ]; then
  if version="$( "${GIT_ROOT}/scripts/cargo.sh" --version 2>/dev/null )"; then
    ok "cargo verfuegbar: ${version}"
  else
    bad "scripts/cargo.sh --version fehlgeschlagen."
  fi
else
  bad "scripts/cargo.sh fehlt oder ist nicht ausfuehrbar."
fi

section "Werkzeuge (optional)"
for tool in shellcheck yamllint bats podman podman-compose; do
  if command -v "${tool}" >/dev/null 2>&1; then
    ok "${tool}"
  else
    warn "${tool} nicht gefunden (nur fuer erweiterte Checks noetig)."
  fi
done

printf '\n'
if [ "${failures}" -ne 0 ]; then
  printf 'doctor.sh: %s Problem(e) gefunden.\n' "${failures}" >&2
  exit 1
fi

printf 'doctor.sh: Projektbasis ist gesund.\n'
exit 0
