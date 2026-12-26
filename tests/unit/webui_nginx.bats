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

# --- Helfer fuer die Rauthy-Allowlist -------------------------------------
# nginx wertet Map-Eintraege mit "~" als PCRE in Dateireihenfolge aus, der
# erste Treffer gewinnt, ohne Treffer gilt default. Diese Helfer lesen genau
# den Map-Block aus nginx.conf und werten ihn gegen einen Pfad aus. Fuer den
# Vergleich mit grep -E wird nur "(?:" zu "(" normalisiert; das aendert die
# Treffersemantik nicht, weil keine Rueckwaertsreferenzen vorkommen.
rauthy_map_block() {
  nginx_active | awk '
    $1 == "map" && $2 == "$uri" { inside = 1 }
    inside { print }
    inside && /\}/ { exit }
  '
}

rauthy_allowed() {
  local uri="$1" block line regex value default=""
  local re_default='^[[:space:]]*default[[:space:]]+([01])[[:space:]]*;'
  local re_entry='^[[:space:]]*~([^[:space:]]+)[[:space:]]+([01])[[:space:]]*;'
  block="$(rauthy_map_block)"
  [ -n "$block" ] || { fail "map \$uri \$rauthy_path_allowed fehlt"; return 1; }
  while IFS= read -r line; do
    if [[ "$line" =~ $re_default ]]; then
      default="${BASH_REMATCH[1]}"
      continue
    fi
    if [[ "$line" =~ $re_entry ]]; then
      regex="${BASH_REMATCH[1]}"
      value="${BASH_REMATCH[2]}"
      regex="${regex//(?:/(}"
      if printf '%s\n' "$uri" | grep -qE -- "$regex"; then
        printf '%s\n' "$value"
        return 0
      fi
    fi
  done <<<"$block"
  printf '%s\n' "$default"
}

# log_format <name>: der vollstaendige log_format-Block (mehrzeilig).
nginx_log_format() {
  nginx_active | awk -v name="$1" '
    $1 == "log_format" && $2 == name { inside = 1 }
    inside { print }
    inside && /;/ { exit }
  '
}

@test "AC5: Nginx lauscht oeffentlich auf 8140 (TLS) und intern auf 8080 (Metriken)" {
  # Oeffentliche TLS-Endstelle (SPECS §15, docs/fine-concept-auth.md);
  # TASK-91: WebUI-Port 8140 (Block 8140-8149), TLS bleibt Pflicht.
  assert_nginx_matches 'listen[[:space:]]+8140[[:space:]]+ssl' || return 1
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
  grep -qE '(8140\}|8140):8140' <<<"$port_line" \
    || fail "WebUI-Port ist nicht 8140->8140 gemappt: $port_line" || return 1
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

@test "R1: nosniff ist je OTLP- und Health-Location gesetzt" {
  local path pattern
  for path in /otel/v1/traces /otel/v1/metrics /otel/v1/logs; do
    pattern="location[[:space:]]*=[[:space:]]*$path"
    assert_location_matches "$pattern" \
      'X-Content-Type-Options[[:space:]]+"?nosniff' || return 1
  done
  # Auch der /otel/-Catch-all und /healthz antworten ohne CSP, aber mit nosniff.
  pattern='location[[:space:]]+/otel/'
  assert_location_matches "$pattern" \
    'X-Content-Type-Options[[:space:]]+"?nosniff' || return 1
  pattern='location[[:space:]]*=[[:space:]]*/healthz'
  assert_location_matches "$pattern" \
    'X-Content-Type-Options[[:space:]]+"?nosniff' || return 1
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

@test "Auth: Allowlist ist fail-closed und laesst nur Login-Pfade durch" {
  local block uri
  block="$(rauthy_map_block)"
  [ -n "$block" ] || { fail "map \$uri \$rauthy_path_allowed fehlt"; return 1; }
  grep -qE '^[[:space:]]*default[[:space:]]+0[[:space:]]*;' <<<"$block" \
    || { fail "Allowlist-Default ist nicht 0 (fail-closed)"; return 1; }

  # Erlaubter Browser-Login und oeffentliche OIDC-Endpunkte.
  [ "$(rauthy_allowed /auth/v1/)" = 1 ] \
    || { fail "/auth/v1/ ist nicht erlaubt"; return 1; }
  [ "$(rauthy_allowed /auth/v1/oidc/authorize)" = 1 ] \
    || { fail "/auth/v1/oidc/authorize ist nicht erlaubt"; return 1; }

  # Verwaltung, die nackte users-Route und Unbekanntes bleiben gesperrt.
  for uri in /auth/v1/admin /auth/v1/admin/users /auth/v1/users /auth/v1/unbekannt; do
    [ "$(rauthy_allowed "$uri")" = 0 ] \
      || { fail "$uri ist nicht gesperrt"; return 1; }
  done
}

@test "Auth: Admin-Pfade unter /auth/v1/ liefern 403 statt Durchreichung" {
  local pattern='location[[:space:]]+~[[:space:]]+.*auth/v1/admin'
  local block
  block="$(location_block "$pattern")"
  [ -n "$block" ] || { fail "Keine Admin-Sperre unter /auth/v1/"; return 1; }

  # Die Sperre wird an ihrem echten Treffer geprueft, nicht am Meldungstext.
  local header regex uri
  header="$(head -n1 <<<"$block")"
  regex="$(sed -nE 's/.*location[[:space:]]+~[[:space:]]+([^[:space:]]+)[[:space:]]*\{.*/\1/p' <<<"$header")"
  [ -n "$regex" ] || { fail "Admin-Location hat kein Regex-Muster: $header"; return 1; }
  regex="${regex//(?:/(}"

  for uri in /auth/v1/admin /auth/v1/admin/users /auth/v1/admin/roles /auth/v1/admin/clients; do
    grep -qE -- "$regex" <<<"$uri" \
      || { fail "Admin-Sperre matcht $uri nicht"; return 1; }
  done
  # Nicht zu breit: normale Auth-Pfade und ein Praefix-Nachbar bleiben frei.
  for uri in /auth/v1/administrator /auth/v1/users /auth/v1/oidc/authorize; do
    ! grep -qE -- "$regex" <<<"$uri" \
      || { fail "Admin-Sperre matcht $uri zu breit"; return 1; }
  done

  assert_location_matches "$pattern" 'return[[:space:]]+403' || return 1
  # Die gesperrten Pfade werden nicht doch an Rauthy weitergeleitet.
  ! grep -q 'proxy_pass' <<<"$block" \
    || fail "Admin-Pfade werden trotz 403 weitergeleitet" || return 1
}

@test "Auth: Auth-Logformat enthaelt keine Query und keinen Referer" {
  local format forbidden
  format="$(nginx_log_format auth_no_query)"
  [ -n "$format" ] || { fail "log_format auth_no_query fehlt"; return 1; }

  grep -qF '$uri' <<<"$format" \
    || { fail "auth_no_query loggt nicht \$uri (Pfad ohne Query)"; return 1; }
  grep -qF '$request_method' <<<"$format" \
    || { fail "auth_no_query loggt die Methode nicht"; return 1; }

  for forbidden in '$http_referer' '$request_uri' '$args' '$query_string' \
    '$http_cookie' '$http_authorization'; do
    ! grep -qF -- "$forbidden" <<<"$format" \
      || { fail "auth_no_query enthaelt $forbidden"; return 1; }
  done
  # $request (mit Query) ist verboten, $request_method nicht.
  ! grep -qE '\$request([^_]|$)' <<<"$format" \
    || { fail "auth_no_query enthaelt \$request inklusive Query"; return 1; }
}

@test "Auth: alle vier Auth-Locations loggen mit auth_no_query" {
  local pattern
  local patterns=(
    'location[[:space:]]+~[[:space:]]+.*auth/v1/admin'
    'location[[:space:]]+/auth/v1/'
    'location[[:space:]]+~[[:space:]]+.*auth/[(]login'
    'location[[:space:]]*=[[:space:]]*/login/oauth2/code/rauthy'
  )
  for pattern in "${patterns[@]}"; do
    assert_location_matches "$pattern" \
      'access_log[[:space:]]+/dev/stdout[[:space:]]+auth_no_query' || return 1
  done
}

@test "Auth: otel_trace off an allen vier Auth-Locations" {
  local pattern
  local patterns=(
    'location[[:space:]]+~[[:space:]]+.*auth/v1/admin'
    'location[[:space:]]+/auth/v1/'
    'location[[:space:]]+~[[:space:]]+.*auth/[(]login'
    'location[[:space:]]*=[[:space:]]*/login/oauth2/code/rauthy'
  )
  # Kein Span auf Auth-Pfaden: die Query traegt code, state und id_token_hint.
  for pattern in "${patterns[@]}"; do
    assert_location_matches "$pattern" 'otel_trace off' || return 1
  done
}

@test "Auth: Map-Wert 0 fuehrt in /auth/v1/ wirklich zum 403-Zweig" {
  local pattern='location[[:space:]]+/auth/v1/'
  local block uri
  block="$(location_block "$pattern")"
  [ -n "$block" ] || { fail "location /auth/v1/ fehlt"; return 1; }

  # Die Location muss den Allowlist-Wert ueberhaupt auswerten ...
  local re_guard="if[[:space:]]*\([[:space:]]*[$]rauthy_path_allowed[[:space:]]*=[[:space:]]*0[[:space:]]*\)"
  grep -qE "$re_guard" <<<"$block" \
    || { fail "/auth/v1/ verzweigt nicht auf \$rauthy_path_allowed = 0"; return 1; }

  # ... und der 0-Zweig muss selbst mit 403 antworten. Map=0 allein sperrt
  # nichts: faellt der return weg, reicht nginx trotzdem an Rauthy durch.
  local if_block
  if_block="$(awk '
    /\$rauthy_path_allowed[[:space:]]*=[[:space:]]*0/ { inside = 1 }
    inside { print }
    inside && /}/ { exit }
  ' <<<"$block")"
  grep -qE 'return[[:space:]]+403' <<<"$if_block" \
    || { fail "Der 0-Zweig liefert kein return 403: $if_block"; return 1; }

  # Beide Pfade sind wirklich Map-Wert 0 und laufen nur ueber den 403-Zweig.
  for uri in /auth/v1/users /auth/v1/unbekannt; do
    [ "$(rauthy_allowed "$uri")" = 0 ] \
      || { fail "$uri hat nicht Map-Wert 0"; return 1; }
  done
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
