#!/usr/bin/env bats
# Linting: shellcheck tests/unit/observability_signals.bats
# Testing: bats tests/unit/observability_signals.bats
# Frameworks: bats, grep
#
# TASK-8 (M7): Observability-Abnahme der Anwendungssignale.
# Vertrag: docs/SPECS.md §7 (Spans, Metriken), docs/observability.md
# (Services und Spans, Metriken) und docs/PROJECT.md (durchgängige
# OpenTelemetry-Instrumentierung).
#
# Geprüft wird aktiver Rust-Code der Dienste, keine Kommentare. Ein Signal gilt
# erst als vorhanden, wenn sein Name im Code steht und die im Vertrag genannten
# Attributschlüssel in derselben Datei vorkommen.

setup() {
  load compose_helpers
  setup_compose_paths
  BACKEND_SRC="$ROOT/services/backend/src"
  FRONTEND_SRC="$ROOT/services/frontend/src"
}

# Alle Zeilen eines Quellbaums mit Datei:Zeile-Präfix, ohne reine
# Kommentarzeilen. Ein fehlendes Verzeichnis liefert leere Ausgabe, damit der
# aufrufende Test rot wird statt still zu bestehen.
active_source() {
  local dir="$1"
  [ -d "$dir" ] || return 0
  grep -rn --include='*.rs' '' "$dir" | grep -vE ':[[:space:]]*//'
}

# assert_signal <dir> <signalname> <attributschlüssel...>
assert_signal() {
  local dir="$1" name="$2"
  shift 2
  local source file file_text needle
  source="$(active_source "$dir")"
  file="$(grep -F -- "$name" <<<"$source" | head -1 | cut -d: -f1)"
  [ -n "$file" ] \
    || { fail "Signal '$name' fehlt in aktivem Code unter $dir"; return 1; }
  file_text="$(grep -vE '^[[:space:]]*//' "$file")"
  for needle in "$@"; do
    grep -qF -- "$needle" <<<"$file_text" \
      || { fail "Signal '$name' nennt '$needle' nicht in $file"; return 1; }
  done
}

@test "M7: Backend-Counter calculator.backend.calculations mit operator und status" {
  assert_signal "$BACKEND_SRC" "calculator.backend.calculations" "operator" "status" || return 1
}

@test "M7: Backend-Histogram calculator.backend.compute.duration mit operator" {
  assert_signal "$BACKEND_SRC" "calculator.backend.compute.duration" "operator" || return 1
}

@test "M7: Frontend-Counter calculator.frontend.requests mit operator und outcome" {
  assert_signal "$FRONTEND_SRC" "calculator.frontend.requests" "operator" "outcome" || return 1
}

@test "M7: Frontend-Histogram calculator.frontend.mq_wait.duration mit operator" {
  assert_signal "$FRONTEND_SRC" "calculator.frontend.mq_wait.duration" "operator" || return 1
}

@test "M7: Backend-Span calculator.compute trägt calculation.id und calculation.operator" {
  assert_signal "$BACKEND_SRC" "calculator.compute" "calculation.id" "calculation.operator" || return 1
}

@test "M7: Frontend-Span frontend.result.consume trägt calculation.id, calculation.result und Span-Link" {
  assert_signal "$FRONTEND_SRC" "frontend.result.consume" "calculation.id" "calculation.result" "SpanLink" || return 1
}
