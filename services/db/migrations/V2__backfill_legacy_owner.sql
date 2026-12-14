-- Herrenlose Alt-Eintraege dem admin-Konto zuordnen (PDR-002 D5,
-- ADR-002 Entscheidung 8). Nichts wird geloescht oder verborgen.
--
-- Der konkrete Sub-Wert des admin-Kontos ist aus dem Repository nicht
-- herleitbar; er kommt aus der Umgebung des Migrationslaufs als
-- app.admin_sub, zum Beispiel:
--   PGOPTIONS='-c app.admin_sub=<sub des admin-Kontos>' <migrate>
-- Ohne gesetzten Wert bricht die Migration ab, sobald es Eintraege ohne
-- Eigentuemer gibt; auf einem leeren Volume ist der Wert nicht noetig.

DO $$
DECLARE
    admin_sub TEXT := NULLIF(current_setting('app.admin_sub', true), '');
BEGIN
    IF EXISTS (SELECT 1 FROM calculations WHERE owner_sub IS NULL) THEN
        IF admin_sub IS NULL THEN
            RAISE EXCEPTION
                'app.admin_sub fehlt, aber calculations enthaelt Eintraege ohne Eigentuemer. Migration mit PGOPTIONS=-c app.admin_sub=<sub des admin-Kontos> ausfuehren.';
        END IF;

        UPDATE calculations
           SET owner_sub = admin_sub,
               owner_name = COALESCE(owner_name, 'admin')
         WHERE owner_sub IS NULL;
    END IF;
END
$$;

ALTER TABLE calculations ALTER COLUMN owner_sub SET NOT NULL;
