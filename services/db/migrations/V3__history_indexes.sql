-- Indizes fuer die Historienabfragen (SPECS Abschnitt 5, design-auth.md
-- Abschnitt 9). Der alte Index bleibt fuer globale Abfragen erhalten; der
-- neue deckt die per-User-Anzeige und die Admin-Union ab.

CREATE INDEX IF NOT EXISTS idx_calculations_created_at_desc
    ON calculations (created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_calculations_owner_created_at_desc
    ON calculations (owner_sub, created_at DESC, id DESC);
