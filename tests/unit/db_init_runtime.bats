#!/usr/bin/env bats
# Linting: shellcheck tests/unit/db_init_runtime.bats
# Testing: bats tests/unit/db_init_runtime.bats
# Frameworks: bats, podman
#
# M6/TASK-7 (Devil-Auflage): Der Init-Hook services/db/01-init.sh wird
# gegen ein echtes PostgreSQL-16-Image mit pg_otel ausgefuehrt (ephemerer
# Container, temporaeres Datenverzeichnis unter tmp/). Geprueft werden
# pg_otel-Extension, Monitor-Rolle, Login mit dem Passwort und das Schema
# calculations, das seit M11 aus den Migrationen kommt. Ohne podman oder
# lokales DB-Image: sauberer skip.
# Kein Netzwerk, keine Secrets (Platzhalter-Passwoerter).

setup() {
  load compose_helpers
  setup_compose_paths
  INIT="$DB_DIR/01-init.sh"
  MIGRATIONS="$DB_DIR/migrations"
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
# Setzt bei Erfolg RESOLVED_DB_IMAGE (Rueckgabe 0), sonst
# RESOLVE_DB_IMAGE_DETAILS mit allen versuchten Kandidaten (Rueckgabe 1).
# Bewusst keine Command-Substitution: globale Variablen ueberleben keine
# Subshell.
resolve_db_image() {
  RESOLVED_DB_IMAGE=""
  RESOLVE_DB_IMAGE_DETAILS=""
  local image="" tried=()

  if image="$(compose_value services.db.image 2>/dev/null)" && [ -n "$image" ]; then
    tried+=("services.db.image=$image")
    if podman image exists "$image" 2>/dev/null; then
      RESOLVED_DB_IMAGE="$image"
      return 0
    fi
  else
    tried+=("podman-compose.yml deklariert kein services.db.image")
  fi

  if command -v podman-compose >/dev/null 2>&1; then
    image="$(env POSTGRES_USER=dummy POSTGRES_PASSWORD=dummy POSTGRES_DB=dummy \
      OTEL_MONITOR_USER=dummy OTEL_MONITOR_PASSWORD=dummy REDIS_PASSWORD=dummy \
      podman-compose -f "$COMPOSE" --dry-run --verbose build db 2>/dev/null |
      sed -n 's/.*[[:space:]]-t[[:space:]]\([^[:space:]]*\).*/\1/p' | head -n 1)"
    if [ -n "$image" ]; then
      tried+=("podman-compose-Build-Tag=$image")
      if podman image exists "$image" 2>/dev/null; then
        RESOLVED_DB_IMAGE="$image"
        return 0
      fi
    else
      tried+=("podman-compose-Build-Tag nicht ermittelbar")
    fi
  fi

  local matches count
  matches="$(podman images --format '{{.Repository}}:{{.Tag}}' |
    grep -E '/[^/:]+_db:[^:]+$' || true)"
  count="$(printf '%s\n' "$matches" | grep -c . || true)"
  if [ "$count" -eq 1 ]; then
    RESOLVED_DB_IMAGE="$matches"
    return 0
  fi
  tried+=("$count lokale _db-Images gefunden (erwartet: genau 1)")

  RESOLVE_DB_IMAGE_DETAILS="$(printf '%s; ' "${tried[@]}")"
  RESOLVE_DB_IMAGE_DETAILS="${RESOLVE_DB_IMAGE_DETAILS%; }"
  return 1
}

@test "M6-T7: 01-init.sh initialisiert pg_otel, Monitor-Rolle und Login; Migrationen legen calculations an" {
  command -v podman >/dev/null 2>&1 \
    || skip "podman oder DB-Image nicht verfuegbar: podman fehlt im PATH"
  required_file "$INIT" || return 1

  resolve_db_image \
    || skip "podman oder DB-Image nicht verfuegbar: $RESOLVE_DB_IMAGE_DETAILS"
  local image="$RESOLVED_DB_IMAGE"

  mkdir -p "$ROOT/tmp"
  WORKDIR="$(mktemp -d "$ROOT/tmp/db-init.XXXXXX")"
  CONTAINER="prover-$(basename "$WORKDIR" | tr '.' '-')"
  local password=dummy

  # Kopie des Init-Hooks: nur tmp/-Dateien werden per :Z umgelabelt, nie die
  # versionierte Datei im Repository.
  cp "$INIT" "$WORKDIR/01-init.sh"
  mkdir -p "$WORKDIR/data" "$WORKDIR/migrations"
  ls "$MIGRATIONS"/V*__*.sql >/dev/null 2>&1 \
    || { fail "keine Migrationen unter $MIGRATIONS gefunden"; return 1; }
  cp "$MIGRATIONS"/V*__*.sql "$WORKDIR/migrations/"

  # Seit M11 legt 01-init.sh nur pg_otel und die Monitoring-Rolle an; das
  # Schema calculations gehoert den Migrationen. Damit der Endzustand
  # deterministisch pruefbar bleibt, laufen sie hier direkt nach 01-init.sh
  # im Init-Lauf (alphabetisch 99-) als Superuser. Der produktive Pfad ueber
  # die Migrator-Rolle ist in db_migrations.bats abgedeckt.
  cat >"$WORKDIR/99-migrations.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
while IFS= read -r file; do
  psql --set ON_ERROR_STOP=1 \
    --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" --file "$file"
done < <(find /migrations -maxdepth 1 -type f -name 'V*__*.sql' | sort -V)
SH
  chmod +x "$WORKDIR/99-migrations.sh"

  podman run -d --name "$CONTAINER" --network none \
    -e POSTGRES_USER=calculator \
    -e POSTGRES_PASSWORD="$password" \
    -e POSTGRES_DB=calculator \
    -e OTEL_MONITOR_USER=otel_monitor \
    -e OTEL_MONITOR_PASSWORD="$password" \
    -e POSTGRES_INITDB_ARGS="--auth-host=scram-sha-256" \
    -v "$WORKDIR/data:/var/lib/postgresql/data:Z" \
    -v "$WORKDIR/01-init.sh:/docker-entrypoint-initdb.d/01-init.sh:ro,Z" \
    -v "$WORKDIR/migrations:/migrations:ro,Z" \
    -v "$WORKDIR/99-migrations.sh:/docker-entrypoint-initdb.d/99-migrations.sh:ro,Z" \
    "$image" >/dev/null \
    || { fail "Container aus $image startet nicht"; return 1; }

  # Die Init-Hooks laufen, bevor der Server final startet. Warten, bis
  # pg_otel, Monitor-Rolle und calculations (aus den Migrationen) alle
  # vorhanden sind (111). Achtung: 111 kann noch der temporaere Init-Server
  # des Entrypoints liefern -- er laeuft ohne TCP-Listener und wird gleich
  # darauf heruntergefahren. Der Login weiter unten wiederholt deshalb, bis
  # der finale Server ihn wirklich akzeptiert.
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

  # Auth ueber TCP statt Unix-Socket: POSTGRES_INITDB_ARGS setzt fuer
  # 127.0.0.1 scram-sha-256, damit der Login das Passwort wirklich prueft
  # und nicht am trust des lokalen Sockets vorbeigeht.
  #
  # Der Login wird bis zu einer Deadline wiederholt: Nach Zustand 111 kann
  # der temporaere Init-Server noch antworten (nur Unix-Socket), waehrend der
  # finale Server erst danach hochkommt. Ohne diese Warteschleife ist der Test
  # von diesem Neustart-Fenster abhaengig (dieselbe Race-Klasse wie in
  # db_migrations.bats).
  local login="" login_output="" login_deadline=$((SECONDS + 90))
  while ((SECONDS < login_deadline)); do
    if login_output="$(podman exec -e PGPASSWORD="$password" "$CONTAINER" \
      psql -h 127.0.0.1 -U otel_monitor -d calculator -tAc 'SELECT 1' 2>&1)" \
      && [ "$login_output" = 1 ]; then
      login=1
      break
    fi
    running="$(podman inspect --format '{{.State.Running}}' "$CONTAINER" 2>/dev/null || echo false)"
    [ "$running" = true ] || break
    sleep 1
  done
  if [ "$login" != 1 ]; then
    podman logs "$CONTAINER" >&2 || true
    fail "Login der Monitor-Rolle mit OTEL_MONITOR_PASSWORD schlaegt fehl (letzte Antwort: ${login_output:-leer})"
    return 1
  fi

  # Gegenprobe: mit falschem Passwort darf der Login nicht gelingen, sonst
  # waere der obige Check wirkungslos.
  local wrong_password="dummy-wrong"
  if podman exec -e PGPASSWORD="$wrong_password" "$CONTAINER" \
    psql -h 127.0.0.1 -U otel_monitor -d calculator -tAc 'SELECT 1' >/dev/null 2>&1; then
    fail "Login gelingt auch mit falschem Passwort -- Passwortpruefung wirkungslos"
    return 1
  fi
}
