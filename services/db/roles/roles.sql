-- Datenbankrollen fuer den Taschenrechner und minimale GRANTs.
--
-- Aufruf als Superuser (POSTGRES_USER) mit den Rollenwerten aus der
-- Umgebung, z. B.:
--   podman-compose exec -T \
--     -e DB_MIGRATOR_USER -e DB_MIGRATOR_PASSWORD \
--     -e DB_FRONTEND_USER -e DB_FRONTEND_PASSWORD \
--     -e DB_BACKEND_USER -e DB_BACKEND_PASSWORD \
--     db psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -f - < roles.sql
--
-- Keine Secrets in dieser Datei: Passwoerter kommen per \getenv aus der
-- Umgebung. Das Skript ist idempotent; vorhandene Rollen werden nicht
-- dupliziert, ihre Passwoerter aber aktualisiert.
--
-- Rollen (ADR-002 Entscheidung 5, docs/fine-concept-auth.md Abschnitt 9.3):
--   migrator     -- DDL der Migrationen
--   frontend_app -- liest (Historie, Einzelabruf)
--   backend_app  -- schreibt und haelt die Retention
-- Die Monitoring-Rolle mit pg_monitor legt ../01-init.sh an.

\set ON_ERROR_STOP on
\set env_error false

\getenv migrator_user DB_MIGRATOR_USER
\getenv migrator_password DB_MIGRATOR_PASSWORD
\getenv frontend_user DB_FRONTEND_USER
\getenv frontend_password DB_FRONTEND_PASSWORD
\getenv backend_user DB_BACKEND_USER
\getenv backend_password DB_BACKEND_PASSWORD

\if :{?migrator_user}
\else
  \warn 'FEHLER: DB_MIGRATOR_USER fehlt.'
  \set env_error true
\endif
\if :{?migrator_password}
\else
  \warn 'FEHLER: DB_MIGRATOR_PASSWORD fehlt.'
  \set env_error true
\endif
\if :{?frontend_user}
\else
  \warn 'FEHLER: DB_FRONTEND_USER fehlt.'
  \set env_error true
\endif
\if :{?frontend_password}
\else
  \warn 'FEHLER: DB_FRONTEND_PASSWORD fehlt.'
  \set env_error true
\endif
\if :{?backend_user}
\else
  \warn 'FEHLER: DB_BACKEND_USER fehlt.'
  \set env_error true
\endif
\if :{?backend_password}
\else
  \warn 'FEHLER: DB_BACKEND_PASSWORD fehlt.'
  \set env_error true
\endif

-- Kein stiller Abbruch: ON_ERROR_STOP macht aus der Exception den
-- psql-Exit-Code 3, und es wurde vorher nichts geaendert.
\if :env_error
  \warn 'FEHLER: Rollenumgebung unvollstaendig; es wurde nichts geaendert.'
  DO $$ BEGIN RAISE EXCEPTION 'Rollenumgebung unvollstaendig'; END $$;
\endif

-- Rollen anlegen (nur wenn sie fehlen) ...
SELECT format('CREATE ROLE %I LOGIN', :'migrator_user')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'migrator_user')
\gexec
SELECT format('CREATE ROLE %I LOGIN', :'frontend_user')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'frontend_user')
\gexec
SELECT format('CREATE ROLE %I LOGIN', :'backend_user')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'backend_user')
\gexec

-- ... und Attribute/Passwoerter idempotent setzen. ALTER ROLE laeuft ohne
-- Existenzpruefung, damit ein geaendertes Passwort auch eine bestehende
-- Rolle erreicht; ON_ERROR_STOP bricht bei Fehlern ab.
SELECT format('ALTER ROLE %I WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD %L', :'migrator_user', :'migrator_password')
\gexec
SELECT format('ALTER ROLE %I WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD %L', :'frontend_user', :'frontend_password')
\gexec
SELECT format('ALTER ROLE %I WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD %L', :'backend_user', :'backend_password')
\gexec

-- Schema-Rechte: migrator darf DDL und die History-Tabelle anlegen,
-- frontend_app und backend_app nur nutzen. PUBLIC bekommt kein CREATE.
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO :"migrator_user", :"frontend_user", :"backend_user";
GRANT CREATE ON SCHEMA public TO :"migrator_user";

-- Bestehende Objekte (Alt-Volume) gehen an die Migrator-Rolle ueber, damit
-- die Migrationen ALTER TABLE ausfuehren duerfen. Auf einem frischen Volume
-- existiert noch nichts; dann greifen die Default-Privileges unten.
SELECT format('ALTER TABLE IF EXISTS public.calculations OWNER TO %I', :'migrator_user')
\gexec
SELECT format('ALTER SEQUENCE IF EXISTS public.calculations_id_seq OWNER TO %I', :'migrator_user')
\gexec

-- Lesen bzw. Lesen/Schreiben je Anwendungsrolle; PUBLIC bekommt nichts.
SELECT 'REVOKE ALL ON TABLE public.calculations FROM PUBLIC'
WHERE to_regclass('public.calculations') IS NOT NULL
\gexec
SELECT format('GRANT SELECT ON TABLE public.calculations TO %I', :'frontend_user')
WHERE to_regclass('public.calculations') IS NOT NULL
\gexec
SELECT format('GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE public.calculations TO %I', :'backend_user')
WHERE to_regclass('public.calculations') IS NOT NULL
\gexec
SELECT format('GRANT USAGE, SELECT ON SEQUENCE public.calculations_id_seq TO %I', :'backend_user')
WHERE to_regclass('public.calculations_id_seq') IS NOT NULL
\gexec

-- Kuenftige Objekte der Migrator-Rolle: gleiche Aufteilung ohne erneuten
-- GRANT-Lauf. frontend_app liest, backend_app schreibt, keine
-- Funktionsausfuehrung fuer PUBLIC.
ALTER DEFAULT PRIVILEGES FOR ROLE :"migrator_user" IN SCHEMA public
    GRANT SELECT ON TABLES TO :"frontend_user";
ALTER DEFAULT PRIVILEGES FOR ROLE :"migrator_user" IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO :"backend_user";
ALTER DEFAULT PRIVILEGES FOR ROLE :"migrator_user" IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO :"backend_user";
ALTER DEFAULT PRIVILEGES FOR ROLE :"migrator_user" IN SCHEMA public
    REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
