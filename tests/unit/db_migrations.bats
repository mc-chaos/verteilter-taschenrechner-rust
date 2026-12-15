#!/usr/bin/env bats
# Linting: shellcheck tests/unit/db_migrations.bats
# Testing: bats tests/unit/db_migrations.bats
# Frameworks: bats, podman, PostgreSQL 16
#
# M11/TASK-33.8.3: Die DB-Artefakte aus services/db werden gegen eine
# Wegwerf-PostgreSQL geprueft: Migrationen V1-V3 (Reihenfolge, Schema,
# Idempotenz, Alt-Daten-Zuordnung), roles.sql (Rollen, minimale Rechte,
# Wiederholbarkeit) und die Abfragen history_user, history_admin und
# retention_user inklusive der Verweigerung fuer das Frontend.
#
# Laufzeit statt Struktur: podman ist vorhanden und ein lokales
# PostgreSQL-16-Image genuegt (pg_otel wird hier nicht gebraucht); die Tests
# fuehren das echte SQL mit ON_ERROR_STOP aus. Ohne podman oder lokales Image:
# sauberer skip. Die Nummerierung der Migrationen ist rein strukturell und
# laeuft immer. Kein Netzwerk, keine Secrets (Platzhalter-Passwoerter).

setup() {
  load compose_helpers
  setup_compose_paths
  MIGRATIONS="$DB_DIR/migrations"
  ROLES_DIR="$DB_DIR/roles"
  QUERIES="$DB_DIR/queries"
  MIGRATOR_USER=prover_migrator
  FRONTEND_USER=prover_frontend
  BACKEND_USER=prover_backend
  DB_PASSWORD=prover-dummy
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

# resolve_pg_image: ermittelt ein lokales PostgreSQL-16-Image, ohne zu raten.
#   1. das gepinnte Basis-Image des DB-Containerfile
#   2. irgendein lokales postgres:16-Image
#   3. das Projekt-DB-Image (basiert ebenfalls auf PostgreSQL 16)
# Setzt bei Erfolg RESOLVED_PG_IMAGE, sonst RESOLVE_PG_IMAGE_DETAILS.
resolve_pg_image() {
  RESOLVED_PG_IMAGE=""
  RESOLVE_PG_IMAGE_DETAILS=""
  local candidate

  candidate=docker.io/library/postgres:16.6-bookworm
  if podman image exists "$candidate" 2>/dev/null; then
    RESOLVED_PG_IMAGE="$candidate"
    return 0
  fi

  candidate="$(podman images --format '{{.Repository}}:{{.Tag}}' 2>/dev/null |
    grep -E '^docker\.io/library/postgres:16([.-]|$)' | head -n 1 || true)"
  if [ -n "$candidate" ]; then
    RESOLVED_PG_IMAGE="$candidate"
    return 0
  fi

  candidate="$(podman images --format '{{.Repository}}:{{.Tag}}' 2>/dev/null |
    grep -E '/[^/:]+_db:[^:]+$' | head -n 1 || true)"
  if [ -n "$candidate" ]; then
    RESOLVED_PG_IMAGE="$candidate"
    return 0
  fi

  RESOLVE_PG_IMAGE_DETAILS="kein lokales postgres:16-Image und kein _db-Image gefunden"
  return 1
}

# start_pg: startet eine Wegwerf-PostgreSQL und wartet, bis die per
# POSTGRES_DB angelegte Datenbank echte Abfragen annimmt.
# Kopiert die SQL-Artefakte nach $WORKDIR (nur tmp wird per :Z umgelabelt,
# nie eine versionierte Datei) und mountet sie schreibgeschuetzt nach /sql.
start_pg() {
  command -v podman >/dev/null 2>&1 \
    || skip "podman fehlt im PATH"
  resolve_pg_image \
    || skip "kein lokales PostgreSQL-Image: $RESOLVE_PG_IMAGE_DETAILS"

  mkdir -p "$ROOT/tmp"
  WORKDIR="$(mktemp -d "$ROOT/tmp/db-migrations.XXXXXX")"
  CONTAINER="prover-$(basename "$WORKDIR" | tr '.' '-')"
  mkdir -p "$WORKDIR/data" "$WORKDIR/sql"
  cp -R "$MIGRATIONS" "$ROLES_DIR" "$QUERIES" "$WORKDIR/sql/"

  podman run -d --name "$CONTAINER" --network none \
    -e POSTGRES_USER=calculator \
    -e POSTGRES_PASSWORD=dummy \
    -e POSTGRES_DB=calculator \
    -e POSTGRES_INITDB_ARGS="--auth-host=scram-sha-256" \
    -v "$WORKDIR/data:/var/lib/postgresql/data:Z" \
    -v "$WORKDIR/sql:/sql:ro,Z" \
    "$RESOLVED_PG_IMAGE" >/dev/null \
    || { fail "Container aus $RESOLVED_PG_IMAGE startet nicht"; return 1; }

  # pg_isready allein genuegt nicht: Der postgres-Entrypoint startet fuer die
  # Init-Skripte einen temporaeren Server und faehrt ihn danach wieder herunter.
  # In diesem Fenster meldet pg_isready "bereit", obwohl die Datenbank noch
  # fehlt oder der Server gerade beendet wird. Erst ein echtes SELECT 1 gegen
  # die Datenbank calculator beweist, dass der Endserver laeuft.
  local deadline=$((SECONDS + 90))
  until podman exec "$CONTAINER" \
    psql -U calculator -d calculator -v ON_ERROR_STOP=1 -c 'SELECT 1' >/dev/null 2>&1; do
    if ((SECONDS >= deadline)); then
      podman logs "$CONTAINER" >&2 || true
      fail "PostgreSQL im Container nimmt nach 90s keine Abfrage auf der Datenbank calculator an"
      return 1
    fi
    sleep 1
  done
}

# exec_psql [ENV=WERT ...] -- [psql-Argumente ...]
# fuehrt psql als Superuser ueber den lokalen Socket aus. ON_ERROR_STOP ist
# immer gesetzt; ein gebrochenes SQL endet damit im Exit-Code statt still.
exec_psql() {
  local envs=()
  while [ $# -gt 0 ] && [ "$1" != "--" ]; do
    envs+=(-e "$1")
    shift
  done
  [ "${1:-}" = "--" ] && shift
  podman exec "${envs[@]}" "$CONTAINER" \
    psql -U calculator -d calculator -v ON_ERROR_STOP=1 "$@"
}

# login_psql <rolle> [psql-Argumente ...]: TCP-Login mit Passwort, damit
# Rechte und Passwort der Rolle wirklich geprueft werden.
login_psql() {
  local user="$1"
  shift
  podman exec -e PGPASSWORD="$DB_PASSWORD" "$CONTAINER" \
    psql -h 127.0.0.1 -U "$user" -d calculator -v ON_ERROR_STOP=1 "$@"
}

# scalar <SQL>: eine Zelle, ohne Kopfzeile und Ausrichtung.
scalar() {
  exec_psql -- -tA -c "$1"
}

migration_files() {
  find "$WORKDIR/sql/migrations" -maxdepth 1 -type f -name 'V*__*.sql' -printf '%f\n' |
    sort -V
}

migration_name() { # <version>
  find "$MIGRATIONS" -maxdepth 1 -type f -name "V$1__*.sql" -printf '%f\n'
}

# migrate_all [ENV=WERT ...]: jede Migration in Versionsreihenfolge, je
# Datei eine Transaktion (-1) wie beim refinery-Runner im migrate-Dienst.
migrate_all() {
  local name count=0
  while IFS= read -r name; do
    count=$((count + 1))
    exec_psql "$@" -- -1 -f "/sql/migrations/$name" || return 1
  done < <(migration_files)
  [ "$count" -gt 0 ] || { fail "keine Migrationen unter $MIGRATIONS gefunden"; return 1; }
}

apply_roles() {
  exec_psql \
    "DB_MIGRATOR_USER=$MIGRATOR_USER" "DB_MIGRATOR_PASSWORD=$DB_PASSWORD" \
    "DB_FRONTEND_USER=$FRONTEND_USER" "DB_FRONTEND_PASSWORD=$DB_PASSWORD" \
    "DB_BACKEND_USER=$BACKEND_USER" "DB_BACKEND_PASSWORD=$DB_PASSWORD" \
    -- -f /sql/roles/roles.sql
}

migrate_as_migrator() {
  local name
  while IFS= read -r name; do
    login_psql "$MIGRATOR_USER" -1 -f "/sql/migrations/$name" || return 1
  done < <(migration_files)
}

# seed_owner <owner_sub> <owner_name> <anzahl> <stunden-offset> [status]
# Deterministische Zeitstempel: innerhalb eines Nutzers ist g=1 am neuesten,
# ein hoeherer Stunden-Offset macht den Nutzer insgesamt neuer. status ist
# optional und steht fuer die Ranking-Tests auf timeout.
seed_owner() {
  local owner="$1" name="$2" count="$3" hours="$4" status="${5:-done}"
  exec_psql -- -c "
    INSERT INTO calculations
      (calculation_id, operand_a, operator, operand_b, result,
       created_at, owner_sub, owner_name, status)
    SELECT gen_random_uuid(), 1, '+', 1, 2,
           TIMESTAMPTZ '2026-01-01 00:00:00+00'
             - (g || ' minutes')::interval
             + ($hours * interval '1 hour'),
           '$owner', '$name', '$status'
    FROM generate_series(1, $count) AS g;"
}

history_user() {
  exec_psql -- -tA -v owner_sub="$1" -f /sql/queries/history_user.sql
}

@test "M11-33.8.3: Migrationen sind lueckenlos und aufsteigend nummeriert" {
  local files name numbers=() n=0 expected
  files=("$MIGRATIONS"/V*__*.sql)
  [ -e "${files[0]}" ] \
    || { fail "keine Migrationen unter $MIGRATIONS gefunden"; return 1; }
  for name in "${files[@]}"; do
    name="$(basename "$name")"
    grep -qE '^V[0-9]+__[a-z0-9_]+\.sql$' <<<"$name" \
      || { fail "Migrationsname folgt nicht dem refinery-Format: $name"; return 1; }
    numbers+=("$(sed -n 's/^V\([0-9]\+\)__.*/\1/p' <<<"$name")")
    n=$((n + 1))
  done
  expected="$(seq 1 "$n" | tr '\n' ' ')"
  [ "$(printf '%s\n' "${numbers[@]}" | sort -n | tr '\n' ' ')" = "$expected" ] \
    || { fail "Versionsnummern nicht lueckenlos/aufsteigend: ${numbers[*]} (erwartet: $expected)"; return 1; }
}

@test "M11-33.8.3: V1-V3 laufen in Reihenfolge durch und sind idempotent" {
  start_pg
  run migrate_all
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }

  # Schema aus V1: Auth-Spalten, Status ohne DEFAULT/NULL, Status-Constraint.
  [ "$(scalar "SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='calculations' AND column_name IN ('owner_sub','owner_name','status')")" -eq 3 ]
  [ "$(scalar "SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='calculations' AND column_name IN ('owner_sub','status') AND is_nullable='NO'")" -eq 2 ]
  [ "$(scalar "SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='calculations' AND column_name IN ('owner_sub','status') AND column_default IS NULL")" -eq 2 ]
  [ "$(scalar "SELECT count(*) FROM pg_constraint WHERE conname='chk_calculations_status' AND conrelid='public.calculations'::regclass")" -eq 1 ]

  # Der Constraint wird wirklich durchgesetzt, nicht nur benannt.
  run exec_psql -- -c "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result, owner_sub, status) VALUES (gen_random_uuid(), 1, '+', 1, 2, 'alice', 'bogus')"
  [ "$status" -ne 0 ]
  [[ "$output" == *chk_calculations_status* ]]

  # Indizes aus V3: Existenz und Spaltenreihenfolge.
  [ "$(scalar "SELECT count(*) FROM pg_indexes WHERE schemaname='public' AND tablename='calculations' AND indexname IN ('idx_calculations_created_at_desc','idx_calculations_owner_created_at_desc')")" -eq 2 ]
  scalar "SELECT indexdef FROM pg_indexes WHERE indexname='idx_calculations_created_at_desc'" \
    | grep -qF '(created_at DESC, id DESC)'
  scalar "SELECT indexdef FROM pg_indexes WHERE indexname='idx_calculations_owner_created_at_desc'" \
    | grep -qF '(owner_sub, created_at DESC, id DESC)'

  # Zweiter Lauf auf einem befuellten Volume: kein Fehler, keine Datenveränderung.
  exec_psql -- -c "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result, owner_sub, owner_name, status) VALUES (gen_random_uuid(), 7, '*', 6, 42, 'alice', 'Alice', 'error')" \
    || return 1
  run migrate_all
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations")" -eq 1 ]
  [ "$(scalar "SELECT owner_sub || '/' || status FROM calculations")" = alice/error ]
}

@test "M11-33.8.3: V2 ordnet Alt-Daten zu und bricht ohne app.admin_sub kontrolliert ab" {
  start_pg
  local v1 v2
  v1="$(migration_name 1)"
  v2="$(migration_name 2)"
  [ -n "$v1" ] && [ -n "$v2" ] \
    || { fail "V1 oder V2 fehlt unter $MIGRATIONS"; return 1; }

  exec_psql -- -1 -f "/sql/migrations/$v1" || return 1
  exec_psql -- -c "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result, owner_name, status) VALUES (gen_random_uuid(), 1, '+', 1, 2, NULL, 'done'), (gen_random_uuid(), 1, '+', 1, 2, 'legacy', 'done')" \
    || return 1

  # Ohne app.admin_sub: kontrollierter Abbruch, nichts geaendert.
  run exec_psql PGOPTIONS= -- -1 -f "/sql/migrations/$v2"
  [ "$status" -ne 0 ] || { echo "$output" >&3; fail "V2 lief ohne app.admin_sub durch"; return 1; }
  [[ "$output" == *"app.admin_sub fehlt"* ]]
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub IS NULL")" -eq 2 ]

  # Mit app.admin_sub: Zuordnung zum admin-Konto, Anzeigename per COALESCE.
  run exec_psql "PGOPTIONS=-c app.admin_sub=admin-legacy-sub" -- -1 -f "/sql/migrations/$v2"
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='admin-legacy-sub'")" -eq 2 ]
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_name='admin'")" -eq 1 ]
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_name='legacy'")" -eq 1 ]
  [ "$(scalar "SELECT is_nullable FROM information_schema.columns WHERE table_name='calculations' AND column_name='owner_sub'")" = NO ]

  # Erneuter Lauf ohne Wert: keine Waisen mehr, also kein Abbruch noetig.
  run exec_psql PGOPTIONS= -- -1 -f "/sql/migrations/$v2"
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }

  # NOT NULL ist jetzt wirksam.
  run exec_psql -- -c "INSERT INTO calculations (calculation_id, operand_a, operator, operand_b, result, status) VALUES (gen_random_uuid(), 1, '+', 1, 2, 'done')"
  [ "$status" -ne 0 ]
}

@test "M11-33.8.3: roles.sql legt Rollen an, ist wiederholbar und vergibt minimale Rechte" {
  start_pg
  run apply_roles
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM pg_roles WHERE rolname IN ('$MIGRATOR_USER','$FRONTEND_USER','$BACKEND_USER') AND rolcanlogin AND NOT rolsuper")" -eq 3 ]
  [ "$(scalar "SELECT count(*) FROM pg_authid WHERE rolname IN ('$MIGRATOR_USER','$FRONTEND_USER','$BACKEND_USER') AND rolpassword IS NOT NULL")" -eq 3 ]

  run migrate_as_migrator
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }

  # Zweiter Lauf auf bestehendem Schema: keine Duplikate, kein Fehler.
  run apply_roles
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM pg_roles WHERE rolname IN ('$MIGRATOR_USER','$FRONTEND_USER','$BACKEND_USER')")" -eq 3 ]
  [ "$(scalar "SELECT tableowner FROM pg_tables WHERE schemaname='public' AND tablename='calculations'")" = "$MIGRATOR_USER" ]

  # Rechte: frontend liest, schreibt nicht; backend schreibt; PUBLIC kein CREATE.
  [ "$(scalar "SELECT has_table_privilege('$FRONTEND_USER','public.calculations','SELECT')")" = t ]
  [ "$(scalar "SELECT has_table_privilege('$FRONTEND_USER','public.calculations','INSERT')")" = f ]
  [ "$(scalar "SELECT has_table_privilege('$FRONTEND_USER','public.calculations','DELETE')")" = f ]
  [ "$(scalar "SELECT has_table_privilege('$BACKEND_USER','public.calculations','INSERT')")" = t ]
  [ "$(scalar "SELECT has_table_privilege('$BACKEND_USER','public.calculations','DELETE')")" = t ]
  [ "$(scalar "SELECT has_schema_privilege('$FRONTEND_USER','public','CREATE')")" = f ]
  [ "$(scalar "SELECT has_schema_privilege('$MIGRATOR_USER','public','CREATE')")" = t ]

  # Das gesetzte Passwort traegt wirklich einen TCP-Login.
  run login_psql "$FRONTEND_USER" -tA -c 'SELECT 1'
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$output" = 1 ]
}

@test "M11-33.8.3: roles.sql verweigert unvollstaendige Umgebung ohne Aenderung" {
  start_pg
  run exec_psql "DB_FRONTEND_USER=$FRONTEND_USER" "DB_FRONTEND_PASSWORD=$DB_PASSWORD" \
    -- -f /sql/roles/roles.sql
  [ "$status" -ne 0 ]
  [[ "$output" == *"Rollenumgebung unvollstaendig"* ]]
  # Ein Teil der Umgebung war gesetzt, trotzdem wurde nichts angelegt.
  [ "$(scalar "SELECT count(*) FROM pg_roles WHERE rolname='$FRONTEND_USER'")" -eq 0 ]
}

@test "M11-33.8.3: history_user liefert die neuesten 10 eigenen Eintraege" {
  start_pg
  run migrate_all
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  seed_owner user-a A-name 12 0 || return 1
  # B ist neuer als A: ohne den owner_sub-Filter waeren B-Zeilen oben.
  seed_owner user-b B-name 3 10 || return 1

  local rows
  rows="$(history_user user-a)"
  [ "$(grep -c . <<<"$rows")" -eq 10 ]
  [ "$(grep -cF 'A-name' <<<"$rows")" -eq 10 ]
  [ "$(grep -cF 'B-name' <<<"$rows")" -eq 0 ]
  # Neuester zuerst bis zum 10. neuesten: die Grenzen sind exakt.
  [ "$(head -n1 <<<"$rows" | cut -d'|' -f1)" = "$(scalar "SELECT id FROM calculations WHERE owner_sub='user-a' ORDER BY created_at DESC, id DESC LIMIT 1")" ]
  [ "$(tail -n1 <<<"$rows" | cut -d'|' -f1)" = "$(scalar "SELECT id FROM calculations WHERE owner_sub='user-a' ORDER BY created_at DESC, id DESC LIMIT 1 OFFSET 9")" ]

  # Kleiner Bestand bleibt vollstaendig, unbekannter Nutzer liefert nichts.
  [ "$(history_user user-b | grep -c .)" -eq 3 ]
  [ -z "$(history_user user-unbekannt)" ]
}

# history_admin <owner_sub>: fuehrt die Abfrage mit gebundenem Parameter aus.
# PREPARE/EXECUTE haelt $1 als echten Parameter; eine Textsubstitution wuerde
# die Bindung nicht pruefen. -q unterdrueckt den PREPARE-Command-Tag.
history_admin() {
  local sql
  sql="$(cat "$QUERIES/history_admin.sql")"
  sql="${sql%;}"
  exec_psql -- -q -tA \
    -c "PREPARE q(text) AS ${sql}; EXECUTE q('$1');"
}

# seed_status <owner> <name> <status>: ein Eintrag mit aktuellem Zeitstempel.
seed_status() {
  exec_psql -- -c "
    INSERT INTO calculations
      (calculation_id, operand_a, operator, operand_b, result,
       created_at, owner_sub, owner_name, status)
    VALUES (gen_random_uuid(), 1, '+', 1, 2, now(), '$1', '$2', '$3');"
}

# selected_ids <rows>: die calculation_ids der Ergebniszeilen als SQL-Liste.
selected_ids() {
  cut -d'|' -f1 <<<"$1" | sed "s/.*/'&'/" | paste -sd, -
}

# count_selected <rows> <bedingung>: zaehlt die gelieferten Zeilen, die in
# calculations zur Bedingung passen. Die Abfrage liefert selbst keinen
# Eigentuemer, deshalb wird ueber die calculation_id zurueckgejoint.
count_selected() {
  local ids
  ids="$(selected_ids "$1")"
  [ -n "$ids" ] || { echo 0; return 0; }
  scalar "SELECT count(*) FROM calculations WHERE calculation_id IN ($ids) AND $2"
}

@test "M11-33.8.3: history_admin vereinigt je Nutzer hoechstens 10 Zeilen und deckelt bei 30" {
  start_pg
  run migrate_all
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  seed_owner user-a A-name 12 0 || return 1
  seed_owner user-b B-name 3 10 || return 1

  local rows
  rows="$(history_admin user-a)"
  # Union: A wird auf 10 gekappt, B vollstaendig aufgenommen.
  [ "$(grep -c . <<<"$rows")" -eq 13 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-a'")" -eq 10 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-b'")" -eq 3 ]

  # Der eigene timeout bleibt sichtbar, ein fremder wird ausgefiltert
  # (docs/SPECS.md §15, FR-06); fremdes done bleibt sichtbar.
  seed_status user-a A-timeout timeout || return 1
  seed_status user-b B-timeout timeout || return 1
  rows="$(history_admin user-a)"
  [ "$(count_selected "$rows" "owner_sub = 'user-a' AND status = 'timeout'")" -eq 1 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-b' AND status = 'timeout'")" -eq 0 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-b' AND status = 'done'")" -eq 3 ]

  # Ranking-Reihenfolge: die Sichtbarkeit muss VOR dem Ranking greifen.
  # Ein fremder Nutzer mit mehr als 10 neueren timeout-Zeilen belegt sonst
  # dessen 10 Rangplaetze; die lesbaren done-Zeilen fielen nach dem Ranking
  # heraus (alte Query: 10 Zeilen, B-done 0). Filtert die Query vor dem
  # Ranking, bleiben die drei done-Zeilen sichtbar (neue Query: 13 Zeilen).
  exec_psql -- -c 'TRUNCATE calculations' || return 1
  seed_owner user-a A-name 12 0 || return 1
  seed_owner user-b B-done 3 -10 done || return 1
  seed_owner user-b B-timeout 12 10 timeout || return 1

  rows="$(history_admin user-a)"
  [ "$(grep -c . <<<"$rows")" -eq 13 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-b' AND status = 'done'")" -eq 3 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-b' AND status = 'timeout'")" -eq 0 ]
  [ "$(count_selected "$rows" "owner_sub = 'user-a'")" -eq 10 ]

  # Vier Nutzer mit je 12 Zeilen: 40 Kandidaten, das LIMIT 30 schneidet ab.
  exec_psql -- -c 'TRUNCATE calculations' || return 1
  seed_owner user-a A-name 12 0 || return 1
  seed_owner user-b B-name 12 1 || return 1
  seed_owner user-c C-name 12 2 || return 1
  seed_owner user-d D-name 12 3 || return 1

  rows="$(history_admin user-a)"
  [ "$(grep -c . <<<"$rows")" -eq 30 ]
  # Kein Nutzer mehr als 10 Zeilen.
  local ids
  ids="$(selected_ids "$rows")"
  [ "$(scalar "SELECT max(c) FROM (SELECT count(*) AS c FROM calculations WHERE calculation_id IN ($ids) GROUP BY owner_sub) AS s")" -eq 10 ]
}

@test "M11-33.8.3: retention_user trimmt nur den aufrufenden Nutzer auf 10 und ist idempotent" {
  start_pg
  run migrate_all
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  seed_owner user-a A-name 12 0 || return 1
  seed_owner user-b B-name 12 10 || return 1
  seed_owner user-c C-name 3 20 || return 1

  local kept_min
  kept_min="$(scalar "SELECT created_at FROM calculations WHERE owner_sub='user-a' ORDER BY created_at DESC, id DESC LIMIT 1 OFFSET 9")"

  run exec_psql -- -v owner_sub=user-a -f /sql/queries/retention_user.sql
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-a'")" -eq 10 ]
  # Es bleiben genau die neuesten 10: die aelteste erhaltene Zeile ist die 10.
  [ "$(scalar "SELECT min(created_at) FROM calculations WHERE owner_sub='user-a'")" = "$kept_min" ]
  # Andere Eigentuemer werden nicht angetastet.
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-b'")" -eq 12 ]

  run exec_psql -- -v owner_sub=user-a -f /sql/queries/retention_user.sql
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-a'")" -eq 10 ]

  # Unter 10 Eintraegen wird nichts geloescht.
  run exec_psql -- -v owner_sub=user-c -f /sql/queries/retention_user.sql
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-c'")" -eq 3 ]
}

@test "M11-33.8.3: retention als frontend_app wird verweigert und aendert nichts" {
  start_pg
  run apply_roles
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  run migrate_as_migrator
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }

  # Schreiben als backend_app belegt dessen Rechte (Tabelle und Sequenz).
  run login_psql "$BACKEND_USER" -c "
    INSERT INTO calculations
      (calculation_id, operand_a, operator, operand_b, result,
       created_at, owner_sub, owner_name, status)
    SELECT gen_random_uuid(), 1, '+', 1, 2,
           TIMESTAMPTZ '2026-01-01 00:00:00+00' - (g || ' minutes')::interval,
           'user-a', 'A-name', 'done'
    FROM generate_series(1, 12) AS g;"
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }

  # Das Frontend hat nur SELECT: die Retention scheitert am DELETE.
  run login_psql "$FRONTEND_USER" -v owner_sub=user-a -f /sql/queries/retention_user.sql
  [ "$status" -ne 0 ] || { echo "$output" >&3; fail "Retention als frontend_app lief durch"; return 1; }
  [[ "$output" == *"permission denied"* ]]
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-a'")" -eq 12 ]

  # Gegenprobe: dieselbe Datei als backend_app trimmt auf 10.
  run login_psql "$BACKEND_USER" -v owner_sub=user-a -f /sql/queries/retention_user.sql
  [ "$status" -eq 0 ] || { echo "$output" >&3; return 1; }
  [ "$(scalar "SELECT count(*) FROM calculations WHERE owner_sub='user-a'")" -eq 10 ]
}
