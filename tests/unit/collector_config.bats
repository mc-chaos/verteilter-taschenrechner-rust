#!/usr/bin/env bats
# Linting: shellcheck tests/unit/collector_config.bats
# Testing: bats tests/unit/collector_config.bats
# Frameworks: bats, python3, pyyaml
#
# TASK-19, Abnahmekriterium 5: Collector Contrib mit OTLP-, PostgreSQL- und
# Redis-Receivern, memory_limiter, filter/drop_healthz und batch.
# Vertrag: docs/SPECS.md §7 (Collector-Konfiguration),
# docs/observability.md (Collector-Pipeline) und docs/security.md
# (Container-Haertung, Secrets).
#
# Prover-Vertrag fuer die implementierende Rolle (warden):
#   - services/otel/otel-collector-config.yaml: Collector-Contrib-Konfiguration.
#   - services/otel/runtime/otel-collector-overlay.yaml: Laufzeit-Overlay
#     (Healthcheck-Extension 13133, Prometheus 8888, Secret-Platzhalter).
#   - podman-compose.yml: otel-collector startet mit beiden --config-Dateien.
# Kommentare in der Konfiguration zaehlen nicht als Nachweis.

setup() {
  load compose_helpers
  setup_compose_paths
  MAIN_CONFIG="$OTEL_DIR/otel-collector-config.yaml"
  OVERLAY_CONFIG="$OTEL_DIR/runtime/otel-collector-overlay.yaml"
}

# Wert aus Hauptkonfiguration oder Overlay (Overlay ueberschreibt).
collector_value() {
  local path="$1"
  yaml_value "$MAIN_CONFIG" "$path" 2>/dev/null \
    || yaml_value "$OVERLAY_CONFIG" "$path"
}

assert_collector_value() {
  local path="$1" expected="$2" actual
  actual="$(collector_value "$path")" \
    || { fail "Collector-Pfad fehlt: $path (erwartet: $expected)"; return 1; }
  [ "$actual" = "$expected" ] \
    || { fail "$path = '$actual', erwartet '$expected'"; return 1; }
}

assert_collector_matches() {
  local path="$1" regex="$2" actual
  actual="$(collector_value "$path")" \
    || { fail "Collector-Pfad fehlt: $path (erwartet Muster: $regex)"; return 1; }
  grep -qE -- "$regex" <<<"$actual" \
    || { fail "$path = '$actual', erwartet Muster '$regex'"; return 1; }
}

# Aktive Zeilen beider Dateien ohne Kommentare.
collector_active_text() {
  cat "$MAIN_CONFIG" "$OVERLAY_CONFIG" | sed -e 's/#.*$//'
}

@test "AC5: Collector startet mit Hauptkonfiguration und Laufzeit-Overlay" {
  required_file "$MAIN_CONFIG" || return 1
  required_file "$OVERLAY_CONFIG" || return 1
  local command
  command="$(compose_value services.otel-collector.command)" \
    || { fail "services.otel-collector.command fehlt"; return 1; }
  grep -qF -- '--config=/etc/otelcol-contrib/otel-collector-config.yaml' <<<"$command" \
    || { fail "Hauptkonfiguration wird nicht geladen: $command"; return 1; }
  grep -qF -- '--config=/etc/otelcol-runtime/otel-collector-overlay.yaml' <<<"$command" \
    || { fail "Overlay wird nicht geladen: $command"; return 1; }
}

@test "AC5: OTLP/gRPC und OTLP/HTTP empfangen auf 4317 und 4318" {
  assert_collector_matches receivers.otlp.protocols.grpc.endpoint '^(0\.0\.0\.0|):4317$' || return 1
  assert_collector_matches receivers.otlp.protocols.http.endpoint '^(0\.0\.0\.0|):4318$' || return 1
}

@test "AC5: PostgreSQL- und Redis-Receiver sammeln alle 30 s" {
  assert_collector_matches receivers.postgresql.endpoint 'db:5432' || return 1
  assert_collector_matches receivers.postgresql.username '^\$\{[^}]*OTEL_MONITOR_USER[^}]*\}$' || return 1
  assert_collector_matches receivers.postgresql.password '^\$\{[^}]*OTEL_MONITOR_PASSWORD[^}]*\}$' || return 1
  assert_collector_value receivers.postgresql.collection_interval "30s" || return 1

  assert_collector_matches receivers.redis.endpoint 'mq:6379' || return 1
  assert_collector_matches receivers.redis.password '^\$\{[^}]*REDIS_PASSWORD[^}]*\}$' || return 1
  assert_collector_value receivers.redis.collection_interval "30s" || return 1
}

@test "AC5: memory_limiter hat Intervall 1 s, Limit 128 MiB und Spike-Limit 32 MiB" {
  assert_collector_value processors.memory_limiter.check_interval "1s" || return 1
  assert_collector_value processors.memory_limiter.limit_mib "128" || return 1
  assert_collector_value processors.memory_limiter.spike_limit_mib "32" || return 1
  # Das alte, vom Collector abgelehnte Schema darf nicht zurueckkehren.
  assert_yaml_absent "$MAIN_CONFIG" processors.memory_limiter.limit || return 1
  assert_yaml_absent "$MAIN_CONFIG" processors.memory_limiter.spike_limit || return 1
}

@test "AC5: batch hat Timeout 5 s und Batchgroesse 512" {
  assert_collector_value processors.batch.timeout "5s" || return 1
  assert_collector_value processors.batch.send_batch_size "512" || return 1
}

@test "AC5: filter/drop_healthz existiert und wirkt nur in der Trace-Pipeline" {
  collector_value processors.filter/drop_healthz >/dev/null \
    || { fail "Processor filter/drop_healthz fehlt"; return 1; }
  assert_collector_value service.pipelines.traces.processors \
    "$(printf 'memory_limiter\nfilter/drop_healthz\nbatch')" || return 1
  assert_collector_value service.pipelines.metrics.processors \
    "$(printf 'memory_limiter\nbatch')" || return 1
  assert_collector_value service.pipelines.logs.processors \
    "$(printf 'memory_limiter\nbatch')" || return 1
}

@test "AC5: Trace-Filter verwirft healthz, Probes, otel_monitor und SELECT 1" {
  local text
  text="$(collector_active_text)"
  local needle
  for needle in 'url.path' 'http.target' 'http.route' 'healthz' 'otel_monitor' 'SELECT 1'; do
    grep -qF -- "$needle" <<<"$text" \
      || { fail "Trace-Filter nennt nicht: $needle"; return 1; }
  done
}

@test "AC5: Export geht per OTLP/gRPC unsicher an oteltui:4317" {
  assert_collector_value exporters.otlp/oteltui.endpoint "oteltui:4317" || return 1
  assert_collector_value exporters.otlp/oteltui.tls.insecure "true" || return 1
  local exporters
  exporters="$(collector_value service.pipelines.traces.exporters)" || return 1
  grep -qxF 'otlp/oteltui' <<<"$exporters" \
    || { fail "Trace-Pipeline exportiert nicht an otlp/oteltui: $exporters"; return 1; }
  grep -qxF 'otlp/oteltui' <<<"$(collector_value service.pipelines.metrics.exporters)" \
    || { fail "Metrik-Pipeline exportiert nicht an otlp/oteltui"; return 1; }
  grep -qxF 'otlp/oteltui' <<<"$(collector_value service.pipelines.logs.exporters)" \
    || { fail "Log-Pipeline exportiert nicht an otlp/oteltui"; return 1; }
}

@test "AC5: Healthcheck 13133 und Prometheus 8888 sind konfiguriert" {
  assert_collector_matches extensions.health_check.endpoint '^(0\.0\.0\.0|):13133$' || return 1
  assert_collector_matches service.telemetry.metrics.address '^(0\.0\.0\.0|\[::\]|):8888$' || return 1
  # Der Collector 0.114.0 akzeptiert telemetry nur unter service.
  assert_yaml_absent "$MAIN_CONFIG" telemetry || return 1
  assert_yaml_absent "$OVERLAY_CONFIG" telemetry || return 1
  local extensions
  extensions="$(collector_value service.extensions)" || return 1
  grep -qxF 'health_check' <<<"$extensions" \
    || { fail "health_check ist nicht aktiviert: $extensions"; return 1; }
}

@test "AC5: nginx-Receiver ist definiert und in der Metrik-Pipeline" {
  assert_collector_matches receivers.nginx.endpoint '^http://webui:8080/nginx_status$' || return 1
  assert_collector_value receivers.nginx.collection_interval "30s" || return 1
  local receivers
  receivers="$(collector_value service.pipelines.metrics.receivers)" || return 1
  grep -qxF 'nginx' <<<"$receivers" \
    || { fail "nginx fehlt in der Metrik-Pipeline: $receivers"; return 1; }
}

@test "AC5: spanmetrics-Connector ist in Trace- und Metrik-Pipeline eingebunden" {
  assert_collector_value connectors.spanmetrics.namespace "traces.span.metrics" || return 1
  local exporters receivers
  exporters="$(collector_value service.pipelines.traces.exporters)" || return 1
  grep -qxF 'spanmetrics' <<<"$exporters" \
    || { fail "spanmetrics fehlt in der Trace-Pipeline: $exporters"; return 1; }
  receivers="$(collector_value service.pipelines.metrics.receivers)" || return 1
  grep -qxF 'spanmetrics' <<<"$receivers" \
    || { fail "spanmetrics fehlt in der Metrik-Pipeline: $receivers"; return 1; }
}

@test "AC5: Debug-Exporter otlphttp/otel_mcp ist standardmaessig deaktiviert" {
  local enabled exporters
  if enabled="$(collector_value exporters.otlphttp/otel_mcp.enabled)"; then
    [ "$enabled" != "true" ] \
      || { fail "Der Debug-Exporter ist aktiviert"; return 1; }
  fi
  exporters="$(collector_value service.pipelines.traces.exporters)" || return 1
  ! grep -qxF 'otlphttp/otel_mcp' <<<"$exporters" \
    || { fail "Der Debug-Exporter ist Teil des normalen Exportwegs"; return 1; }
}
