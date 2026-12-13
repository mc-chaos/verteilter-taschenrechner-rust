#!/usr/bin/env bash
# Linting: shellcheck scripts/cargo.sh
# Testing: scripts/cargo.sh --version
# Frameworks: podman, Rust (cargo, rustfmt, clippy)
#
# Gepinnter cargo-Wrapper. Der Host stellt kein Rust bereit; jeder cargo-
# Aufruf laeuft in einem vollstaendig gepinnten Container-Image. CARGO_HOME,
# TMPDIR und das target-Verzeichnis liegen unterhalb der Git-Wurzel, es
# landet nichts in $HOME. Das Projektverzeichnis wird mit :Z gemountet, und
# --userns=keep-id sorgt dafuer, dass erzeugte Dateien dem aufrufenden
# Benutzer gehoeren (keine root-eigenen Dateien im Arbeitsbaum).
#
# Toolchain-Image (Default, per RUST_TOOLCHAIN_IMAGE ueberschreibbar):
#   localhost/calc-rust-toolchain:1.100.1
#   Basis: docker.io/library/rust:1.100.1 (vollstaendig gepinnt).
#   Das offizielle Image nutzt das rustup-Profil "minimal" und enthaelt kein
#   rustfmt/clippy; beide werden im Derivat nachinstalliert
#   (Containerfile: .tools/rust-toolchain.Containerfile).
set -euo pipefail

# Das gepinnte Image ist der Default; RUST_TOOLCHAIN_IMAGE erlaubt dem
# CI-Workflow, denselben Tag fuer den Image-Build und diesen Wrapper zu setzen.
IMAGE="${RUST_TOOLCHAIN_IMAGE:-localhost/calc-rust-toolchain:1.100.1}"

# Optionale Host-Umgebungsvariablen, die in den Container durchgereicht werden.
# Nur gesetzte (nicht-leere) Variablen erzeugen einen -e-Eintrag; es entsteht
# nie ein leerer env-Eintrag.
E2E_ENV_ARGS=()
if [ -n "${E2E_BASE_URL:-}" ]; then
  E2E_ENV_ARGS+=("-e" "E2E_BASE_URL")
fi
usage() {
  cat <<'USAGE'
Verwendung: scripts/cargo.sh [--help] <cargo-argumente...>

  Fuehrt cargo in einem gepinnten Rust-Container aus. Alle Argumente werden
  unveraendert an cargo durchgereicht; der Exit-Status von cargo wird
  zurueckgegeben.

  Optionen:
    --help    Zeigt diese Hilfe.

  Beispiele:
    scripts/cargo.sh --version
    scripts/cargo.sh fmt --all -- --check
    scripts/cargo.sh clippy --workspace --all-targets -- -D warnings
    scripts/cargo.sh test --workspace
USAGE
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

GIT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "${GIT_ROOT}" ]; then
  printf 'FEHLER: scripts/cargo.sh muss innerhalb eines Git-Repositories laufen.\n' >&2
  exit 1
fi

mkdir -p "${GIT_ROOT}/tmp/cargo-home" "${GIT_ROOT}/tmp" "${GIT_ROOT}/target"

if ! podman image exists "${IMAGE}" >/dev/null 2>&1; then
  printf 'FEHLER: Toolchain-Image "%s" fehlt.\n' "${IMAGE}" >&2
  printf '  Erzeugen mit:\n' >&2
  printf '    podman build -t %s -f .tools/rust-toolchain.Containerfile .tools/\n' "${IMAGE}" >&2
  exit 1
fi

exec podman run --rm \
  --userns=keep-id \
  -v "${GIT_ROOT}:/workdir:Z" \
  -w /workdir \
  -e CARGO_HOME=/workdir/tmp/cargo-home \
  -e CARGO_TARGET_DIR=/workdir/target \
  -e TMPDIR=/workdir/tmp \
  "${E2E_ENV_ARGS[@]}" \
  "${IMAGE}" \
  cargo "$@"
