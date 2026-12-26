#!/usr/bin/env bats
# Linting: shellcheck tests/unit/compose_stack.bats
# Testing: bats tests/unit/compose_stack.bats
# Frameworks: bats, python3, pyyaml
#
# TASK-19, Abnahmekriterien 1, 2, 6, 7 und 8: Topologie, Exposition,
# Haertung, Secrets und Healthchecks des Compose-Stacks.
# Vertrag: docs/SPECS.md §6 (Container-Topologie und Haertung),
# docs/architecture.md (Container und Betrieb), docs/observability.md
# (Gateway und Readiness) und docs/security.md (Exposition, Secrets,
# Container-Haertung).
#
# Prover-Vertrag fuer die implementierende Rolle (warden):
#   - podman-compose.yml: elf Dienste `webui`, `frontend`, `backend`, `db`,
#     `mq`, `otel-collector`, `issuer-proxy`, `oteltui`, `migrate`, `step-ca`,
#     `rauthy`; Netze `edge_net`, `core_net`, `metrics_net` und `auth_net`.
#     Der Collector teilt den Netz-Namespace des issuer-proxy; die
#     Netzzugehoerigkeit des Collectors steht deshalb am Proxy.
#   - config/env-template bleibt die einzige versionierte Konfiguration;
#     `config/local-secrets.conf` ist gitignored und wird nur zur Laufzeit
#     per env_file geladen.
# Kommentare in der Konfiguration zaehlen nicht als Nachweis.

setup() {
  load compose_helpers
  setup_compose_paths
}

@test "AC1: edge_net enthaelt nur webui und frontend, metrics_net nur webui und Collector, auth_net nur die Auth-Teilnehmer" {
  assert_compose_value networks.edge_net.driver bridge || return 1
  assert_compose_value services.webui.networks "$(printf 'edge_net\nmetrics_net\nauth_net')" \
    || return 1
  assert_compose_value services.frontend.networks "$(printf 'edge_net\ncore_net\nauth_net')" \
    || return 1
  # F-34: eigener interner Metrik-Pfad fuer den stub_status-Scrape, ohne
  # Host-Port und ohne Zugang zu DB/MQ/Backend.
  assert_compose_value networks.metrics_net.internal "true" || return 1
  assert_compose_value networks.metrics_net.ipam.config.0.subnet "172.30.77.0/24" || return 1
  # Der Collector laeuft im Netz-Namespace des issuer-proxy; die Netze und
  # DNS-Aliase liegen deshalb am Proxy. Der Alias otel-collector haelt den
  # Namen des Collectors auf allen drei Netzen stabil.
  assert_compose_value services.otel-collector.network_mode "service:issuer-proxy" \
    || return 1
  assert_compose_value services.issuer-proxy.networks \
    '{"auth_net": {"aliases": ["otel-collector"]}, "core_net": {"aliases": ["otel-collector"]}, "metrics_net": {"aliases": ["otel-collector"]}}' \
    || return 1
  # M11 (docs/fine-concept-auth.md Abschnitt 2.8): internes auth_net ohne
  # Host-Port fuer IdP, CA und die Dienste, die Tokens selbst pruefen.
  # edge_net behaelt seine Zwei-Dienste-Grenze; rauthy und step-ca haengen
  # in keinem anderen Netz.
  assert_compose_value networks.auth_net.internal "true" || return 1
  assert_compose_value services.rauthy.networks "auth_net" || return 1
  assert_compose_value services.step-ca.networks "auth_net" || return 1
  assert_compose_value services.backend.networks "$(printf 'core_net\nauth_net')" \
    || return 1
  # DB, MQ, TUI und der einmalige Migrationslauf bleiben reine core_net-Dienste.
  local service
  for service in db mq oteltui migrate; do
    assert_compose_value "services.$service.networks" "core_net" || return 1
  done
}

@test "AC1: core_net enthaelt frontend, backend, db, mq, otel-collector und oteltui" {
  assert_compose_value networks.core_net.driver bridge || return 1
  local service
  for service in backend db mq oteltui; do
    assert_service_network "$service" core_net || return 1
  done
  # Der Collector haengt ueber den geteilten Netz-Namespace des issuer-proxy
  # in core_net; der Proxy selbst muss dort Mitglied sein.
  assert_compose_value services.otel-collector.network_mode "service:issuer-proxy" \
    || return 1
  assert_service_network issuer-proxy core_net || return 1
  assert_service_network frontend core_net || return 1
  # webui hat in core_net nichts zu suchen.
  local networks
  networks="$(compose_value services.webui.networks)" || return 1
  ! grep -qxF core_net <<<"$networks" \
    || fail "webui haengt unerlaubt in core_net" || return 1
}

@test "AC1: der Stack besteht aus genau den elf spezifizierten Diensten" {
  assert_compose_keys services \
    "$(printf 'backend\ndb\nfrontend\nissuer-proxy\nmigrate\nmq\notel-collector\noteltui\nrauthy\nstep-ca\nwebui')" \
    || return 1
}

@test "AC2: nur webui bindet einen Host-Port an Loopback 8140" {
  local service port
  for service in frontend backend db mq otel-collector oteltui migrate step-ca rauthy; do
    assert_service_no_host_port "$service" || return 1
  done

  port="$(compose_value services.webui.ports.0)" \
    || { fail "webui hat keine Portfreigabe"; return 1; }
  grep -qE '(127\.0\.0\.1|LOOPBACK_BIND)' <<<"$port" \
    || { fail "webui bindet nicht an Loopback: $port"; return 1; }
  # TASK-91: TLS-Endstelle auf 8140 (Block 8140-8149); 8080 bleibt nur
  # der interne nginx_status-Listener ohne Host-Mapping.
  grep -qE ':(8140|\$\{WEBUI_PORT[^}]*\}):8140$' <<<"$port" \
    || { fail "webui mappt nicht auf 8140:8140: $port"; return 1; }
  ! grep -q '0\.0\.0\.0' <<<"$port" \
    || { fail "webui bindet an alle Adressen: $port"; return 1; }
}

@test "AC6: alle Dienste setzen no-new-privileges, alle ausser db verwerfen Capabilities" {
  local service
  for service in webui frontend backend mq otel-collector oteltui; do
    assert_service_hardened "$service" || return 1
  done
  # Die Datenbank laeuft mit dem root-Einstiegspunkt des postgres-Images;
  # SPECS §6 fordert fuer sie nur no-new-privileges und ein Named Volume.
  assert_compose_value services.db.security_opt.0 "no-new-privileges:true" || return 1
}

@test "AC6: Images sind gepinnt, kein latest" {
  local service image
  for service in mq otel-collector oteltui; do
    image="$(compose_value "services.$service.image")" \
      || { fail "$service hat kein Image"; return 1; }
    ! grep -qE '(:latest$|:latest@)' <<<"$image" \
      || { fail "$service nutzt latest: $image"; return 1; }
    grep -qE '(:[^/:@]+|@sha256:[0-9a-f]{64})$' <<<"$image" \
      || { fail "$service hat keinen gepinnten Tag: $image"; return 1; }
  done
}

@test "AC6: Laufzeit-UIDs entsprechen der Spezifikation" {
  assert_compose_matches services.webui.user '^101(:101)?$' || return 1
  assert_compose_matches services.frontend.user '^10001(:10001)?$' || return 1
  assert_compose_matches services.backend.user '^10001(:10001)?$' || return 1
  assert_compose_value services.otel-collector.user "10001:10001" || return 1

  local user
  user="$(compose_value services.oteltui.user)" \
    || { fail "oteltui laeuft ohne user-Angabe (non-root gefordert)"; return 1; }
  ! grep -qE '^0(:0)?$' <<<"$user" \
    || { fail "oteltui laeuft als root: $user"; return 1; }
}

@test "AC6: Root-Dateisystem ist schreibgeschuetzt und /tmp als tmpfs" {
  local service
  for service in webui frontend backend mq otel-collector oteltui; do
    assert_service_read_only "$service" || return 1
  done
  for service in webui frontend backend mq oteltui; do
    assert_compose_value "services.$service.tmpfs.0" "/tmp" || return 1
  done
}

@test "AC7: local-secrets.conf ist gitignored und unter config/ ist nur env-template und Markdown-Doku versioniert" {
  local tracked unexpected
  git -C "$ROOT" check-ignore -q config/local-secrets.conf \
    || { fail "config/local-secrets.conf ist nicht gitignored"; return 1; }
  ! git -C "$ROOT" ls-files --error-unmatch config/local-secrets.conf >/dev/null 2>&1 \
    || { fail "config/local-secrets.conf ist versioniert"; return 1; }
  # Der Test schuetzt vor Secrets unter config/, nicht vor Dokumentation.
  # Erlaubt sind deshalb nur env-template und nicht-geheime Markdown-Doku
  # (derzeit codemap.md). Jede andere Datei - insbesondere local-secrets.conf
  # oder neue Nicht-MD-Dateien - bleibt ein Fehler; es gibt keine pauschale
  # Ausnahme fuer beliebige Endungen.
  tracked="$(git -C "$ROOT" ls-files config)"
  [ -n "$tracked" ] || { fail "Unter config/ ist keine Konfiguration versioniert"; return 1; }
  unexpected="$(printf '%s\n' "$tracked" | grep -vE '^config/(env-template|.*\.md)$' || true)"
  [ -z "$unexpected" ] \
    || { fail "Unter config/ ist nicht erlaubte Datei versioniert: $unexpected"; return 1; }
}

@test "AC7: env-template enthaelt nur Platzhalter" {
  local values
  values="$(grep -vE '^[[:space:]]*(#|$)' "$ROOT/config/env-template" \
    | sed -E 's/^[A-Z0-9_]+=//')"
  [ -n "$values" ] || { fail "env-template hat keine Variablen"; return 1; }
  local value
  while IFS= read -r value; do
    grep -qE '^<[A-Z0-9_]+>$' <<<"$value" \
      || { fail "env-template enthaelt einen echten Wert: $value"; return 1; }
  done <<<"$values"

  # Der Collector-Client heisst OIDC_COLLECTOR_CLIENT_*; OIDC_JWKS_URL ist
  # kein Template-Schluessel mehr (das Frontend nutzt die Introspektion).
  grep -qE '^OIDC_COLLECTOR_CLIENT_ID=<OIDC_COLLECTOR_CLIENT_ID>$' \
    "$ROOT/config/env-template" \
    || { fail "env-template nennt OIDC_COLLECTOR_CLIENT_ID nicht"; return 1; }
  grep -qE '^RAUTHY_INTERNAL_URL=<RAUTHY_INTERNAL_URL>$' "$ROOT/config/env-template" \
    || { fail "env-template nennt RAUTHY_INTERNAL_URL nicht"; return 1; }
  local retired
  for retired in OIDC_JWKS_URL OIDC_CLIENT_ID_COLLECTOR OIDC_CLIENT_SECRET_COLLECTOR; do
    if grep -qE "^${retired}=" "$ROOT/config/env-template"; then
      fail "env-template enthaelt noch den alten Namen $retired"
      return 1
    fi
  done
}

# TASK-76: Der Collector validiert OTLP-Tokens gegen Issuer und Collector-
# Audience. Beide Werte muessen als :?-Pflicht durchgereicht werden; ohne sie
# startet der Collector mit leerer OIDC-Konfiguration statt abzubrechen.
@test "AC2: OIDC_AUDIENCE_COLLECTOR ist in jedem Verbraucher :?-Pflicht" {
  local service
  for service in frontend backend otel-collector; do
    assert_compose_value "services.$service.environment.OIDC_AUDIENCE_COLLECTOR" \
      '${OIDC_AUDIENCE_COLLECTOR:?OIDC_AUDIENCE_COLLECTOR fehlt}' || return 1
  done
  assert_compose_value services.otel-collector.environment.OIDC_ISSUER \
    '${OIDC_ISSUER:?OIDC_ISSUER fehlt}' || return 1
}

@test "AC7: Secrets kommen nur per environment-Interpolation aus der Startumgebung" {
  local service entries
  # Kein Dienst laedt local-secrets.conf als env_file.
  for service in webui frontend backend db mq otel-collector oteltui migrate step-ca rauthy; do
    if entries="$(compose_value "services.$service.env_file")"; then
      ! grep -q 'local-secrets' <<<"$entries" \
        || { fail "$service laedt local-secrets.conf als env_file"; return 1; }
    fi
  done
  git -C "$ROOT" check-ignore -q config/local-secrets.conf \
    || { fail "config/local-secrets.conf ist nicht gitignored"; return 1; }

  # Jeder Dienst erhaelt nur die benoetigten Schluessel, exakt. Die Rollen-
  # Variablen der Datenbank sind M11-Stand (services/db/02-roles.sh); sie sind
  # keine Lockerung, sondern ebenfalls ausschliesslich interpoliert.
  assert_compose_keys services.db.environment \
    "$(printf 'DB_BACKEND_PASSWORD\nDB_BACKEND_USER\nDB_FRONTEND_PASSWORD\nDB_FRONTEND_USER\nDB_MIGRATOR_PASSWORD\nDB_MIGRATOR_USER\nOTEL_MONITOR_PASSWORD\nOTEL_MONITOR_USER\nPOSTGRES_DB\nPOSTGRES_HOST_AUTH_METHOD\nPOSTGRES_PASSWORD\nPOSTGRES_USER')" \
    || return 1
  # F-35: Host-Auth ist explizit gepinnt, kein Verlass auf den Image-Standard.
  assert_compose_value services.db.environment.POSTGRES_HOST_AUTH_METHOD "scram-sha-256" \
    || return 1
  assert_compose_keys services.mq.environment "REDIS_PASSWORD" || return 1
  assert_compose_keys services.otel-collector.environment \
    "$(printf 'OIDC_AUDIENCE_COLLECTOR\nOIDC_ISSUER\nOTEL_MONITOR_PASSWORD\nOTEL_MONITOR_USER\nREDIS_PASSWORD')" \
    || return 1
  # TASK-88: Das Frontend spricht gRPC mit dem Backend; der Env-Key heisst
  # BACKEND_GRPC_URL (Default-Ziel http://backend:50051, SPECS §4/§6).
  # BACKEND_SOAP_URL ist ersetzt, nicht zusaetzlich vorhanden.
  assert_compose_keys services.frontend.environment \
    "$(printf 'BACKEND_GRPC_URL\nOIDC_AUDIENCE_BACKEND\nOIDC_AUDIENCE_COLLECTOR\nOIDC_AUDIENCE_FRONTEND\nOIDC_AUTHORIZE_URL\nOIDC_CA_CERT_PATH\nOIDC_CLIENT_ID_BFF\nOIDC_CLIENT_SECRET_BFF\nOIDC_COLLECTOR_CLIENT_ID\nOIDC_COLLECTOR_CLIENT_SECRET\nOIDC_END_SESSION_URL\nOIDC_INTROSPECTION_URL\nOIDC_ISSUER\nOIDC_POST_LOGOUT_REDIRECT_URI\nOIDC_REDIRECT_URI\nOIDC_TOKEN_URL\nOTEL_EXPORTER_OTLP_ENDPOINT\nOTEL_SERVICE_NAME\nSESSION_SECRET\ndatabase_url\nredis_url')" \
    || return 1
  assert_compose_value services.frontend.environment.BACKEND_GRPC_URL "http://backend:50051" \
    || return 1
  assert_compose_absent services.frontend.environment.BACKEND_SOAP_URL || return 1
  assert_compose_keys services.backend.environment \
    "$(printf 'OIDC_AUDIENCE_BACKEND\nOIDC_AUDIENCE_COLLECTOR\nOIDC_AUTHORIZE_URL\nOIDC_CA_CERT_PATH\nOIDC_COLLECTOR_CLIENT_ID\nOIDC_COLLECTOR_CLIENT_SECRET\nOIDC_END_SESSION_URL\nOIDC_INTROSPECTION_URL\nOIDC_ISSUER\nOIDC_JWKS_URL\nOIDC_TOKEN_URL\nOTEL_EXPORTER_OTLP_ENDPOINT\nOTEL_SERVICE_NAME\ndatabase_url\nredis_url')" \
    || return 1
  assert_compose_keys services.webui.environment \
    "$(printf 'STEP_CA_PROVISIONER\nSTEP_CA_PROVISIONER_PASSWORD\nSTEP_CA_URL')" \
    || return 1
  assert_compose_keys services.migrate.environment \
    "$(printf 'MIGRATIONS_DIR\nPGOPTIONS\ndatabase_url')" || return 1
  assert_compose_keys services.rauthy.environment \
    "$(printf 'BOOTSTRAP_API_KEY\nBOOTSTRAP_API_KEY_SECRET\nENC_KEYS\nENC_KEY_ACTIVE\nHQL_NODE_ID\nHQL_SECRET_API\nHQL_SECRET_RAFT\nPUB_URL\nRP_ID\nRP_ORIGIN\nTLS_CERT\nTLS_GENERATE_SELF_SIGNED\nTLS_KEY')" || return 1
  assert_compose_absent services.oteltui.environment || return 1

  # Die alten Env-Namen sind ersetzt, nicht zusaetzlich vorhanden: Die
  # Zielvertraege heissen OIDC_*_AUDIENCE_*, OIDC_*_CLIENT_ID_* und
  # OIDC_COLLECTOR_CLIENT_*. OIDC_JWKS_URL existiert nur noch im Backend
  # (interner Endpunkt); das Frontend nutzt den Introspektions-Endpunkt.
  for key in OIDC_AUDIENCE OIDC_CLIENT_ID OIDC_CLIENT_SECRET \
    OIDC_CLIENT_ID_COLLECTOR OIDC_CLIENT_SECRET_COLLECTOR OIDC_JWKS_URL; do
    assert_compose_absent "services.frontend.environment.$key" || return 1
  done
  for key in OIDC_AUDIENCE OIDC_CLIENT_ID OIDC_CLIENT_SECRET \
    OIDC_CLIENT_ID_COLLECTOR OIDC_CLIENT_SECRET_COLLECTOR; do
    assert_compose_absent "services.backend.environment.$key" || return 1
  done

  # Secret-Schluessel werden ausschliesslich interpoliert, nie literal gesetzt.
  local pattern='^\$\{[A-Z0-9_]+:\?[^}]+\}$'
  assert_compose_matches services.db.environment.POSTGRES_PASSWORD "$pattern" || return 1
  assert_compose_matches services.db.environment.OTEL_MONITOR_PASSWORD "$pattern" || return 1
  assert_compose_matches services.db.environment.DB_MIGRATOR_PASSWORD "$pattern" || return 1
  assert_compose_matches services.db.environment.DB_FRONTEND_PASSWORD "$pattern" || return 1
  assert_compose_matches services.db.environment.DB_BACKEND_PASSWORD "$pattern" || return 1
  assert_compose_matches services.mq.environment.REDIS_PASSWORD "$pattern" || return 1
  assert_compose_matches services.otel-collector.environment.REDIS_PASSWORD "$pattern" || return 1
  assert_compose_matches services.otel-collector.environment.OTEL_MONITOR_PASSWORD "$pattern" \
    || return 1
  assert_compose_matches services.frontend.environment.OIDC_CLIENT_SECRET_BFF "$pattern" \
    || return 1
  assert_compose_matches services.frontend.environment.OIDC_COLLECTOR_CLIENT_SECRET "$pattern" \
    || return 1
  assert_compose_matches services.frontend.environment.SESSION_SECRET "$pattern" || return 1
  assert_compose_matches services.backend.environment.OIDC_COLLECTOR_CLIENT_SECRET "$pattern" \
    || return 1
  assert_compose_matches services.webui.environment.STEP_CA_PROVISIONER_PASSWORD "$pattern" \
    || return 1
  assert_compose_matches services.step-ca.environment.DOCKER_STEPCA_INIT_PASSWORD "$pattern" \
    || return 1
  assert_compose_matches services.rauthy.environment.BOOTSTRAP_API_KEY "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.BOOTSTRAP_API_KEY_SECRET "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.PUB_URL "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.ENC_KEYS "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.ENC_KEY_ACTIVE "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.HQL_SECRET_RAFT "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.HQL_SECRET_API "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.HQL_NODE_ID "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.RP_ID "$pattern" || return 1
  assert_compose_matches services.rauthy.environment.RP_ORIGIN "$pattern" || return 1
  # TLS-Kette statt selbstsigniert: Rauthy nutzt ein step-ca-Leaf, nginx und
  # die Dienste vertrauen der geteilten step-ca-Root.
  assert_compose_value services.rauthy.environment.TLS_GENERATE_SELF_SIGNED "false" || return 1
  assert_compose_value services.rauthy.environment.TLS_CERT "/app/tls/tls.crt" || return 1
  assert_compose_value services.rauthy.environment.TLS_KEY "/app/tls/tls.key" || return 1
  assert_compose_value services.frontend.environment.OIDC_CA_CERT_PATH "/etc/ssl/step-ca/ca.crt" \
    || return 1
  assert_compose_value services.backend.environment.OIDC_CA_CERT_PATH "/etc/ssl/step-ca/ca.crt" \
    || return 1
  assert_compose_value services.frontend.volumes.0 "step_ca_root:/etc/ssl/step-ca:ro" || return 1
  assert_compose_value services.backend.volumes.0 "step_ca_root:/etc/ssl/step-ca:ro" || return 1
  assert_compose_value services.step-ca.volumes.1 "nginx_certs:/nginx-certs" || return 1
  assert_compose_value services.step-ca.volumes.2 "step_ca_root:/step-ca-root" || return 1
  assert_compose_value services.step-ca.volumes.3 "rauthy_tls:/rauthy-tls" || return 1

  # Interne IdP-Endpunkte laufen ueber die Container-URL, der Issuer bleibt
  # die oeffentliche Origin. Rauthy 0.38 fuehrt alle OIDC-Endpunkte unter
  # /auth/v1/oidc/; OIDC_ISSUER endet auf /auth/v1/ und ist die Basis der
  # Browser-URLs.
  assert_compose_value services.frontend.environment.OIDC_ISSUER '${OIDC_ISSUER:?OIDC_ISSUER fehlt}' \
    || return 1
  assert_compose_value services.frontend.environment.OIDC_AUTHORIZE_URL \
    '${OIDC_ISSUER:?OIDC_ISSUER fehlt}oidc/authorize' || return 1
  # Die Redirect-URIs leiten sich aus WEBUI_PORT ab, statt fest auf 8443
  # verdrahtet zu sein: Ein anderer Port muss Frontend-Callback und
  # Rauthy-Registrierung (scripts/rauthy-bootstrap.sh, PUBLIC_ORIGIN)
  # zusammenhalten. Der :?-Guard bricht ohne WEBUI_PORT ab, statt still 8443
  # anzunehmen.
  assert_compose_value services.frontend.environment.OIDC_REDIRECT_URI \
    'https://localhost:${WEBUI_PORT:?WEBUI_PORT fehlt}/login/oauth2/code/rauthy' \
    || return 1
  assert_compose_value services.frontend.environment.OIDC_POST_LOGOUT_REDIRECT_URI \
    'https://localhost:${WEBUI_PORT:?WEBUI_PORT fehlt}/' || return 1
  assert_compose_value services.frontend.environment.OIDC_TOKEN_URL \
    '${RAUTHY_INTERNAL_URL:?RAUTHY_INTERNAL_URL fehlt}/auth/v1/oidc/token' || return 1
  assert_compose_value services.frontend.environment.OIDC_INTROSPECTION_URL \
    '${RAUTHY_INTERNAL_URL:?RAUTHY_INTERNAL_URL fehlt}/auth/v1/oidc/introspect' || return 1
  assert_compose_value services.frontend.environment.OIDC_END_SESSION_URL \
    '${OIDC_ISSUER:?OIDC_ISSUER fehlt}oidc/logout' || return 1
  assert_compose_value services.backend.environment.OIDC_AUTHORIZE_URL \
    '${OIDC_ISSUER:?OIDC_ISSUER fehlt}oidc/authorize' || return 1
  assert_compose_value services.backend.environment.OIDC_JWKS_URL \
    '${RAUTHY_INTERNAL_URL:?RAUTHY_INTERNAL_URL fehlt}/auth/v1/oidc/certs' || return 1
  assert_compose_value services.backend.environment.OIDC_TOKEN_URL \
    '${RAUTHY_INTERNAL_URL:?RAUTHY_INTERNAL_URL fehlt}/auth/v1/oidc/token' || return 1
  assert_compose_value services.backend.environment.OIDC_INTROSPECTION_URL \
    '${RAUTHY_INTERNAL_URL:?RAUTHY_INTERNAL_URL fehlt}/auth/v1/oidc/introspect' || return 1
  assert_compose_value services.backend.environment.OIDC_END_SESSION_URL \
    '${OIDC_ISSUER:?OIDC_ISSUER fehlt}oidc/logout' || return 1

  # Verbindungs-URLs beziehen die Zugangsdaten nur per Interpolation, und die
  # Anwendung nutzt ihre DB-Rolle statt des postgres-Superusers.
  assert_compose_value services.frontend.environment.database_url \
    'postgres://${DB_FRONTEND_USER:?DB_FRONTEND_USER fehlt}:${DB_FRONTEND_PASSWORD:?DB_FRONTEND_PASSWORD fehlt}@db:5432/${POSTGRES_DB:?POSTGRES_DB fehlt}' \
    || return 1
  assert_compose_value services.backend.environment.database_url \
    'postgres://${DB_BACKEND_USER:?DB_BACKEND_USER fehlt}:${DB_BACKEND_PASSWORD:?DB_BACKEND_PASSWORD fehlt}@db:5432/${POSTGRES_DB:?POSTGRES_DB fehlt}' \
    || return 1
  assert_compose_value services.migrate.environment.database_url \
    'postgres://${DB_MIGRATOR_USER:?DB_MIGRATOR_USER fehlt}:${DB_MIGRATOR_PASSWORD:?DB_MIGRATOR_PASSWORD fehlt}@db:5432/${POSTGRES_DB:?POSTGRES_DB fehlt}' \
    || return 1
  assert_compose_matches services.frontend.environment.redis_url '\$\{REDIS_PASSWORD' || return 1
  assert_compose_matches services.backend.environment.redis_url '\$\{REDIS_PASSWORD' || return 1
  ! grep -q 'POSTGRES_PASSWORD' <<<"$(compose_value services.frontend.environment.database_url)" \
    || { fail "frontend verbindet als Superuser"; return 1; }
  ! grep -q 'POSTGRES_PASSWORD' <<<"$(compose_value services.backend.environment.database_url)" \
    || { fail "backend verbindet als Superuser"; return 1; }
}

@test "AC8: db-Healthcheck entspricht der Spezifikation" {
  assert_compose_matches services.db.healthcheck.test.1 'pg_isready' || return 1
  assert_compose_value services.db.healthcheck.interval "10s" || return 1
  assert_compose_value services.db.healthcheck.timeout "5s" || return 1
  assert_compose_value services.db.healthcheck.retries "12" || return 1
  assert_compose_value services.db.healthcheck.start_period "10s" || return 1
}

@test "AC8: mq-Healthcheck ist ein authentifiziertes PING" {
  assert_compose_matches services.mq.healthcheck.test.1 'redis-cli ping' || return 1
  assert_compose_matches services.mq.healthcheck.test.1 '(REDISCLI_AUTH|-a )' || return 1
  assert_compose_value services.mq.healthcheck.interval "10s" || return 1
  assert_compose_value services.mq.healthcheck.timeout "3s" || return 1
  assert_compose_value services.mq.healthcheck.retries "12" || return 1
  assert_compose_value services.mq.healthcheck.start_period "5s" || return 1
}

@test "AC8: frontend-Healthcheck und Abhaengigkeiten entsprechen der Spezifikation" {
  assert_compose_matches services.frontend.healthcheck.test.1 '(curl|urllib).*localhost:8000/healthz' || return 1
  assert_compose_matches services.frontend.healthcheck.test.1 '(--max-time 2|timeout=2)' || return 1
  assert_compose_value services.frontend.healthcheck.interval "10s" || return 1
  assert_compose_value services.frontend.healthcheck.timeout "3s" || return 1
  assert_compose_value services.frontend.healthcheck.retries "12" || return 1
  assert_compose_value services.frontend.healthcheck.start_period "20s" || return 1
  assert_compose_value services.frontend.depends_on.db.condition "service_healthy" || return 1
  assert_compose_value services.frontend.depends_on.mq.condition "service_healthy" || return 1
  assert_compose_value services.frontend.depends_on.backend.condition "service_healthy" || return 1
  assert_compose_value services.frontend.depends_on.otel-collector.condition "service_started" || return 1
}

@test "AC8: backend-Healthcheck und Abhaengigkeiten entsprechen der Spezifikation" {
  assert_compose_matches services.backend.healthcheck.test.1 '(curl|urllib).*localhost:8001/healthz' || return 1
  assert_compose_matches services.backend.healthcheck.test.1 '(--max-time 2|timeout=2)' || return 1
  assert_compose_value services.backend.healthcheck.interval "10s" || return 1
  assert_compose_value services.backend.healthcheck.timeout "3s" || return 1
  assert_compose_value services.backend.healthcheck.retries "12" || return 1
  assert_compose_value services.backend.healthcheck.start_period "20s" || return 1
  assert_compose_value services.backend.depends_on.db.condition "service_healthy" || return 1
  assert_compose_value services.backend.depends_on.mq.condition "service_healthy" || return 1
  assert_compose_value services.backend.depends_on.otel-collector.condition "service_started" || return 1
}

@test "AC8: webui, Collector und oteltui haben keinen Compose-Healthcheck" {
  assert_compose_absent services.webui.healthcheck || return 1
  assert_compose_value services.webui.depends_on.frontend.condition "service_healthy" || return 1

  assert_compose_absent services.otel-collector.healthcheck || return 1
  assert_compose_value services.otel-collector.depends_on.db.condition "service_healthy" || return 1
  assert_compose_value services.otel-collector.depends_on.mq.condition "service_healthy" || return 1
  assert_compose_value services.otel-collector.depends_on.oteltui.condition "service_started" || return 1

  assert_compose_absent services.oteltui.healthcheck || return 1
  assert_service_no_host_port oteltui || return 1
}
