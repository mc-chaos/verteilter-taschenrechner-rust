#!/usr/bin/env bats
# Linting: shellcheck tests/unit/db_init_runtime.bats
# Testing: bats tests/unit/db_init_runtime.bats
# Frameworks: bats, podman
#
# M6/TASK-7 (Devil-Auflage): Der Init-Hook services/db/01-init.sh wird
# gegen ein echtes PostgreSQL-16-Image mit pg_otel ausgefuehrt (ephemerer
# Container, temporaeres Datenverzeichnis unter tmp/). Geprueft werden
# pg_otel-Extension, Monitor-Rolle, Login mit dem Passwort und das Schema
# calculations. Ohne podman oder lokales DB-Image: sauberer skip.
# Kein Netzwerk, keine Secrets (Platzhalter-Passwoerter).

setup() {
  load compose_helpers
  setup_compose_paths
  INIT="$DB_DIR/01-init.sh"
  WORKDIR=""
  CONTAINER=""
}

teardown() {
  if [ -n "$CONTAINER" ]; then
    podman rm -f "$CONTAINER" >/dev/null 2>&1 || true
  fi
  # Das Datenverzeichnis gehoert nach dem Lauf dem postgres-User des
  # Containers (Subuid). Im User-Namespace von podman darf ich es loeschen.
  if [ -n "$WORKDIR" ] && [ -d "$WORKDIR" ]; then
    if command -v podman >/dev/null 2>&1; then
      podman unshare find "$WORKDIR" -mindepth 1 -delete 2>/dev/null || true
    fi
    rmdir "$WORKDIR" 2>/dev/null || true
  fi
}

# resolve_db_image: ermittelt das lokale Datenbank-Image, ohne zu raten.
#   1. explizit deklariertes Image in podman-compose.yml (services.db.image)
#   2. der Build-Tag, den podman-compose fuer diesen Checkout selbst ableitet
#   3. das eindeutige lokale Image der Compose-Service db (<projekt>_db)
# Liefert das erste vorhandene Image, sonst Exit 1.
resolve_db_image() {
  local image=""
  if image="$(compose_value services.db.image 2>/dev/null)" && [ -n "$image" ]; then
    printf '%s\n' "$image"
    return 0
  fi

  if command -v podman-compose >/dev/null 2>&1; then
    image="$(env POSTGRES_USER=dummy POSTGRES_PASSWORD=dummy POSTGRES_DB=dummy \
      OTEL_MONITOR_USER=dummy OTEL_MONITOR_PASSWORD=dummy REDIS_PASSWORD=dummy \
      podman-compose -f "$COMPOSE" --dry-run --verbose build db 2>/dev/null |
      sed -n 's/.*[[:space:]]-t[[:space:]]\([^[:space:]]*\).*/\1/p' | head -n 1)"
    if [ -n "$image" ] && podman image exists "$image" 2>/dev/null; then
      printf '%s\n' "$image"
      return 0
    fi
  fi

  local matches count
  matches="$(podman images --format '{{.Repository}}:{{.Tag}}' |
    grep -E '/[^/:]+_db:[^:]+$' || true)"
  count="$(printf '%s\n' "$matches" | grep -c . || true)"
  if [ "$count" -eq 1 ]; then
    printf '%s\n' "$matches"
    return 0
  fi
  return 1
}

@test "M6-T7: 01-init.sh initialisiert pg_otel, Monitor-Rolle, Login und calculations" {
  command -v podman >/dev/null 2>&1 || skip "podman nicht verfuegbar"
  required_file "$INIT" || return 1

  local image
  if ! image="$(resolve_db_image)"; then
    skip "Datenbank-Image nicht ermittelbar oder nicht lokal vorhanden (podman-compose.yml deklariert kein services.db.image)"
  fi

  WORKDIR="$(mktemp -d "$ROOT/tmp/db-init.XXXXXX")"
  CONTAINER="prover-$(basename "$WORKDIR" | tr '.' '-')"
  local password=dummy

  # Kopie des Init-Hooks: nur tmp/-Dateien werden per :Z umgelabelt, nie die
  # versionierte Datei im Repository.
  cp "$INIT" "$WORKDIR/01-init.sh"
  mkdir -p "$WORKDIR/data"

  podman run -d --name "$CONTAINER" \
    -e POSTGRES_USER=calculator \
    -e POSTGRES_PASSWORD="$password" \
    -e POSTGRES_DB=calculator \
    -e OTEL_MONITOR_USER=otel_monitor \
    -e OTEL_MONITOR_PASSWORD="$password" \
    -v "$WORKDIR/data:/var/lib/postgresql/data:Z" \
    -v "$WORKDIR/01-init.sh:/docker-entrypoint-initdb.d/01-init.sh:ro,Z" \
    "$image" >/dev/null \
    || { fail "Container aus $image startet nicht"; return 1; }

  # Der Init-Hook laeuft, bevor der Server final startet. Warten, bis
  # pg_otel, Monitor-Rolle und calculations alle vorhanden sind (111).
  local deadline=$((SECONDS + 90)) state="" running
  while ((SECONDS < deadline)); do
    state="$(podman exec "$CONTAINER" psql -U calculator -d calculator -tAc \
      "SELECT (SELECT count(*) FROM pg_extension WHERE extname = 'pg_otel')::text || (SELECT count(*) FROM pg_roles WHERE rolname = 'otel_monitor')::text || (SELECT count(*) FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'calculations')::text;" \
      2>/dev/null || true)"
    [ "$state" = "111" ] && break
    running="$(podman inspect --format '{{.State.Running}}' "$CONTAINER" 2>/dev/null || echo false)"
    [ "$running" = true ] || break
    sleep 1
  done
  if [ "$state" != "111" ]; then
    podman logs "$CONTAINER" >&2 || true
    fail "Init-Hook nicht abgeschlossen (Zustand: ${state:-leer}, erwartet 111 = pg_otel|Rolle|calculations)"
    return 1
  fi

  # initdb setzt fuer 127.0.0.1 standardmaessig trust; ein Passwort waere
  # damit wirkungslos. Fuer die Lebensdauer des Containers gilt dort
  # scram-sha-256, damit der Login das Passwort wirklich prueft.
  podman exec "$CONTAINER" sh -c \
    'sed -i -E "s|^(host[[:space:]]+all[[:space:]]+all[[:space:]]+127\.0\.0\.1/32[[:space:]]+)trust|\1scram-sha-256|" "$PGDATA/pg_hba.conf" && psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -tAc "SELECT pg_reload_conf()" >/dev/null' \
    || { fail "pg_hba.conf konnte nicht auf scram-sha-256 umgestellt werden"; return 1; }

  local login=""
  login="$(podman exec -e PGPASSWORD="$password" "$CONTAINER" \
    psql -h 127.0.0.1 -U otel_monitor -d calculator -tAc 'SELECT 1' 2>/dev/null)" || true
  [ "$login" = 1 ] \
    || { fail "Login der Monitor-Rolle mit OTEL_MONITOR_PASSWORD schlaegt fehl"; return 1; }

  # Gegenprobe: mit falschem Passwort darf der Login nicht gelingen, sonst
  # waere der obige Check wirkungslos.
  local wrong_password="dummy-wrong"
  if podman exec -e PGPASSWORD="$wrong_password" "$CONTAINER" \
    psql -h 127.0.0.1 -U otel_monitor -d calculator -tAc 'SELECT 1' >/dev/null 2>&1; then
    fail "Login gelingt auch mit falschem Passwort -- Passwortpruefung wirkungslos"
    return 1
  fi
}
