#!/usr/bin/env bash
# Linting: shellcheck .githooks/autohook.sh
# Testing: bash -n .githooks/autohook.sh; manuell mit install/uninstall
# Frameworks: git, bash
#
# Autohook-Dispatcher: installiert Hook-Wrapper in das gemeinsame Git-Hook-
# Verzeichnis und fuehrt die versionierten Hook-Skripte unter
# .githooks/hooks/ aus. Worktree-faehig ueber `git rev-parse --git-common-dir`.
set -euo pipefail

GIT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "${GIT_ROOT}" ]; then
  printf 'FEHLER: Kein Git-Repository gefunden.\n' >&2
  exit 1
fi
export TMPDIR="${GIT_ROOT}/tmp"
mkdir -p "${TMPDIR}"

MARKER="Autohook wrapper"

usage() {
  cat <<'USAGE'
Verwendung: .githooks/autohook.sh <install|uninstall|<hook-typ>> [argumente...]

  install      Installiert Wrapper fuer alle Hook-Typen unter .githooks/hooks/.
  uninstall    Entfernt zuvor installierte Autohook-Wrapper.
  <hook-typ>   Fuehrt alle Hook-Skripte des Typs (z. B. pre-push) aus.
USAGE
}

common_hooks_dir() {
  local common_dir
  common_dir="$(git rev-parse --git-common-dir)"
  case "${common_dir}" in
    /*) printf '%s\n' "${common_dir}" ;;
    *) printf '%s/%s\n' "${GIT_ROOT}" "${common_dir}" ;;
  esac
}

install_hooks() {
  local hooks_dir hook_type target wrapper
  hooks_dir="$(common_hooks_dir)/hooks"
  mkdir -p "${hooks_dir}"

  for type_dir in "${GIT_ROOT}"/.githooks/hooks/*/; do
    [ -d "${type_dir}" ] || continue
    hook_type="$(basename "${type_dir}")"
    target="${hooks_dir}/${hook_type}"

    if [ -e "${target}" ] || [ -L "${target}" ]; then
      if ! grep -q "${MARKER}" "${target}" 2>/dev/null; then
        mv "${target}" "${target}.pre-autohook.bak"
        printf 'Hinweis: vorhandener Hook %s gesichert als %s.pre-autohook.bak\n' \
          "${hook_type}" "${target}"
      fi
    fi

    wrapper="#!/usr/bin/env bash
# ${MARKER} fuer '${hook_type}'. Verwaltet von .githooks/autohook.sh.
exec \"\$(git rev-parse --show-toplevel)/.githooks/autohook.sh\" \"${hook_type}\" \"\$@\"
"
    printf '%s' "${wrapper}" >"${target}"
    chmod u+x "${target}"
    printf 'Installiert: %s\n' "${target}"
  done
}

uninstall_hooks() {
  local hooks_dir hook_type target
  hooks_dir="$(common_hooks_dir)/hooks"
  for target in "${hooks_dir}"/*; do
    [ -f "${target}" ] || continue
    if grep -q "${MARKER}" "${target}" 2>/dev/null; then
      hook_type="$(basename "${target}")"
      rm -f "${target}"
      if [ -f "${target}.pre-autohook.bak" ]; then
        mv "${target}.pre-autohook.bak" "${target}"
      fi
      printf 'Entfernt: %s\n' "${hook_type}"
    fi
  done
}

run_hook() {
  local hook_type="$1"
  shift
  local hook_dir="${GIT_ROOT}/.githooks/hooks/${hook_type}"
  local hook

  if [ ! -d "${hook_dir}" ]; then
    return 0
  fi

  for hook in "${hook_dir}"/*; do
    [ -f "${hook}" ] || continue
    [ -x "${hook}" ] || continue
    "${hook}" "$@"
  done

  return 0
}

main() {
  if [ "$#" -eq 0 ]; then
    usage
    exit 1
  fi

  case "$1" in
    install)
      install_hooks
      ;;
    uninstall)
      uninstall_hooks
      ;;
    -h | --help | help)
      usage
      ;;
    *)
      run_hook "$@"
      ;;
  esac
}

main "$@"
