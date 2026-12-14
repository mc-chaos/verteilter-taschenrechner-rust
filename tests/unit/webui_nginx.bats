#!/usr/bin/env bats
# Linting: shellcheck tests/unit/webui_nginx.bats
# Testing: bats tests/unit/webui_nginx.bats
# Frameworks: bats
#
# TASK-18, Abnahmekriterien 5-9: Nginx als einzige Host-Schnittstelle.
# Vertrag: docs/SPECS.md §8 (Nginx-Regeln), docs/security.md und
# docs/observability.md. Kommentare in der Konfiguration zählen nicht.

setup() {
  load webui_helpers
  setup_webui_paths
}

@test "AC5: Nginx lauscht oeffentlich auf 8443 (TLS) und intern auf 8080 (Metriken)" {
  # Oeffentliche TLS-Endstelle (SPECS §15, docs/fine-concept-auth.md).
  assert_nginx_matches 'listen[[:space:]]+8443[[:space:]]+ssl' || return 1
  # Der Klartext-Port 8080 bleibt nur intern fuer den /nginx_status-Scrape
  # ueber metrics_net erhalten und ist kein Host-Port.
  assert_nginx_matches 'listen[[:space:]]+8080' || return 1
}

@test "AC5: WebUI ist der einzige Host-Port und an Loopback gebunden" {
  local compose="$ROOT/podman-compose.yml"
  required_file "$compose" || return 1

  local count
  count="$(grep -cE '^[[:space:]]*ports:' "$compose")"
  [ "$count" -eq 1 ] \
    || fail "Erwartet genau eine ports:-Angabe im Stack, gefunden: $count" || return 1

  local port_line
  port_line="$(awk '
    /^  [A-Za-z0-9_.-]+:/ { svc = $1; sub(/:$/, "", svc) }
    svc == "webui" && /ports:/ { inports = 1; next }
    inports && /^[[:space:]]*-/ { print; next }
    inports { exit }
  ' "$compose")"
  [ -n "$port_line" ] || fail "WebUI hat keine Portfreigabe" || return 1
  grep -qE '(127\.0\.0\.1|LOOPBACK_BIND)' <<<"$port_line" \
    || fail "WebUI-Port ist nicht an Loopback gebunden: $port_line" || return 1
  grep -qE '(8443\}|8443):8443' <<<"$port_line" \
    || fail "WebUI-Port ist nicht 8443->8443 gemappt: $port_line" || return 1
  # 8080 ist nur der interne Metrik-Port und darf nicht am Host erscheinen.
  ! grep -qE ':8080([}"[:space:]]|$)' <<<"$port_line" \
    || fail "WebUI exponiert den internen Metrik-Port 8080 am Host: $port_line" || return 1
  ! grep -q '0\.0\.0\.0' <<<"$port_line" \
    || fail "WebUI-Port bindet an alle Adressen: $port_line" || return 1
}

@test "AC6: server_tokens off, Sicherheitsheader und CSP" {
  assert_nginx_contains 'server_tokens off' || return 1
  assert_nginx_matches 'X-Content-Type-Options[[:space:]]+"?nosniff' || return 1
  assert_nginx_matches 'X-Frame-Options[[:space:]]+"?DENY' || return 1
  assert_nginx_matches 'Referrer-Policy[[:space:]]+"?no-referrer' || return 1
  assert_nginx_matches 'Permissions-Policy[[:space:]]+"?camera=\(\), microphone=\(\), geolocation=\(\)' || return 1

  local flat csp
  flat="$(nginx_flat)" || return 1
  csp="default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'"
  grep -qF -- "$csp" <<<"$flat" \
    || fail "Content-Security-Policy entspricht nicht der Spezifikation" || return 1
}

@test "AC7: API wird mit Rate-Limit weitergeleitet" {
  assert_nginx_matches 'limit_req_zone[^;]*rate=30r/s' || return 1
  assert_nginx_contains 'limit_req_status 429' || return 1

  local api='location[[:space:]]+[^/]*/api/'
  assert_location_contains "$api" 'proxy_pass http://frontend:8000' || return 1
  assert_location_matches "$api" 'limit_req' || return 1
  assert_location_matches "$api" 'burst=60' || return 1
  assert_location_matches "$api" 'nodelay' || return 1
}

@test "AC7: exakte OTLP-Pfade erlauben nur POST mit 256 KiB und Rate-Limit" {
  local path pattern
  for path in /otel/v1/traces /otel/v1/metrics /otel/v1/logs; do
    pattern="location[[:space:]]*=[[:space:]]*$path"
    assert_location_matches "$pattern" 'POST' || return 1
    assert_location_matches "$pattern" 'client_max_body_size[[:space:]]+(256k|262144)' || return 1
    assert_location_matches "$pattern" 'limit_req' || return 1
    assert_location_matches "$pattern" 'burst=60' || return 1
    assert_location_matches "$pattern" 'nodelay' || return 1
    assert_location_matches "$pattern" 'otel_trace off' || return 1
  done
}

@test "AC7: andere /otel/-Pfade liefern 404 ohne statischen Fallback" {
  local pattern='location[[:space:]]+/otel/'
  assert_location_contains "$pattern" 'return 404' || return 1
  local block
  block="$(location_block "$pattern")"
  ! grep -q 'try_files' <<<"$block" \
    || fail "Der /otel/-Catch-all fällt auf statische Auslieferung zurück" || return 1
}

@test "AC8: /healthz antwortet 200 ok ohne Access-Log und Tracing" {
  local pattern='location[[:space:]]*=[[:space:]]*/healthz'
  assert_location_matches "$pattern" 'return 200' || return 1
  assert_location_matches "$pattern" 'ok' || return 1
  assert_location_matches "$pattern" 'access_log off' || return 1
  assert_location_matches "$pattern" 'otel_trace off' || return 1
  local block
  block="$(location_block "$pattern")"
  ! grep -q 'proxy_pass' <<<"$block" \
    || fail "/healthz darf nicht an das Frontend weitergeleitet werden" || return 1
}

@test "AC8: /nginx_status erlaubt nur das Metrik-Netz und verweigert sonst" {
  local pattern='location[[:space:]]*=[[:space:]]*/nginx_status'
  assert_location_matches "$pattern" 'stub_status' || return 1
  assert_location_matches "$pattern" 'allow[[:space:]]+172\.30\.77\.0/24' || return 1
  assert_location_matches "$pattern" 'deny[[:space:]]+all' || return 1
  assert_location_matches "$pattern" 'access_log off' || return 1

  local block allow_line deny_line
  block="$(location_block "$pattern")"
  [ -n "$block" ] || { fail "location /nginx_status fehlt"; return 1; }
  # Reihenfolge zaehlt: allow muss vor deny all stehen, sonst wird das
  # Metrik-Netz trotz allow verworfen.
  allow_line="$(grep -nE 'allow[[:space:]]+172\.30\.77\.0/24' <<<"$block" | cut -d: -f1)"
  deny_line="$(grep -nE 'deny[[:space:]]+all' <<<"$block" | cut -d: -f1)"
  [ -n "$allow_line" ] && [ -n "$deny_line" ] && [ "$allow_line" -lt "$deny_line" ] \
    || { fail "allow 172.30.77.0/24 muss vor deny all stehen"; return 1; }
  # Keine pauschale Freigabe.
  ! grep -qE 'allow[[:space:]]+(all|0\.0\.0\.0/0)' <<<"$block" \
    || { fail "/nginx_status ist pauschal freigegeben"; return 1; }
}

@test "AC9: HTML ist no-store, Assets no-cache, etag und if_modified_since off" {
  assert_nginx_matches 'Cache-Control[[:space:]]+"?no-store' || return 1
  assert_nginx_matches 'Cache-Control[[:space:]]+"?no-cache' || return 1
  assert_nginx_contains 'etag off' || return 1
  assert_nginx_contains 'if_modified_since off' || return 1
}

@test "AC9: Nginx ersetzt das Trace-Metaelement dynamisch" {
  local flat
  flat="$(nginx_flat)" || return 1
  grep -q 'sub_filter' <<<"$flat" \
    || fail "Kein sub_filter in der Nginx-Konfiguration" || return 1
  grep -q 'otel-traceparent' <<<"$flat" \
    || fail "sub_filter zielt nicht auf otel-traceparent" || return 1
  grep -q '\$otel_trace_id' <<<"$flat" \
    || fail "Die Trace-ID wird nicht eingesetzt" || return 1
  grep -q '\$otel_span_id' <<<"$flat" \
    || fail "Die Span-ID wird nicht eingesetzt" || return 1
}

@test "Auth: /auth/v1/ wird an Rauthy durchgereicht" {
  local pattern='location[[:space:]]+/auth/v1/'
  assert_location_contains "$pattern" 'proxy_pass https://rauthy:8443' || return 1
  assert_location_matches "$pattern" 'proxy_ssl_verify[[:space:]]+on' || return 1
  # Der Pfad bleibt unveraendert, der Client-Host wird weitergegeben.
  assert_location_matches "$pattern" 'proxy_set_header[[:space:]]+Host[[:space:]]+\$host' || return 1
}

@test "Auth: Admin-Pfade unter /auth/v1/ liefern 403 statt Durchreichung" {
  local pattern='location[[:space:]]+~.*auth/v1.*admin'
  assert_location_matches "$pattern" 'return[[:space:]]+403' || return 1

  local block
  block="$(location_block "$pattern")"
  [ -n "$block" ] || { fail "Keine Admin-Sperre unter /auth/v1/"; return 1; }

  local name
  for name in admin users roles clients; do
    grep -qF -- "$name" <<<"$block" \
      || fail "Admin-Pfad $name ist nicht gesperrt" || return 1
  done

  # Die gesperrten Pfade werden nicht doch an Rauthy weitergeleitet.
  ! grep -q 'proxy_pass' <<<"$block" \
    || fail "Admin-Pfade werden trotz 403 weitergeleitet" || return 1
}

@test "Auth: BFF-Pfade /auth/login|logout|callback gehen an das Frontend" {
  local pattern='location.*login.*logout.*callback'
  local block
  block="$(location_block "$pattern")"
  [ -n "$block" ] || { fail "Kein BFF-Block fuer login/logout/callback"; return 1; }

  assert_location_contains "$pattern" 'proxy_pass http://frontend:8000' || return 1

  local path
  for path in login logout callback; do
    grep -qF -- "$path" <<<"$block" \
      || fail "BFF-Pfad $path fehlt" || return 1
  done

  # Diese Pfade sind BFF-Session und kein Rauthy-Proxy.
  ! grep -q 'proxy_pass https://rauthy' <<<"$block" \
    || fail "BFF-Pfade werden an Rauthy statt an das Frontend geroutet" || return 1
}

@test "OTLP: Authorization-Header wird unveraendert durchgereicht" {
  local path pattern block
  for path in /otel/v1/traces /otel/v1/metrics /otel/v1/logs; do
    pattern="location[[:space:]]*=[[:space:]]*$path"
    assert_location_matches "$pattern" 'proxy_set_header[[:space:]]+Authorization[[:space:]]+\$http_authorization' || return 1
    block="$(location_block "$pattern")"
    # Kein fest einprogrammierter Token und kein Umschreiben des Headers.
    ! grep -qE 'Authorization[[:space:]]+["'"'"']?[Bb]earer' <<<"$block" \
      || fail "Authorization wird in $path fest gesetzt statt durchgereicht" || return 1
  done
}

@test "OTLP: eigene Rate-Limit-Zone ist definiert und angewandt" {
  assert_nginx_matches 'limit_req_zone[^;]*zone=otel_limit' || return 1
  local path pattern
  for path in /otel/v1/traces /otel/v1/metrics /otel/v1/logs; do
    pattern="location[[:space:]]*=[[:space:]]*$path"
    assert_location_matches "$pattern" 'limit_req[[:space:]]+zone=otel_limit' || return 1
  done
}
