-- M11: Basisschema fuer ein frisches Volume und Auth-Spalten an calculations.
-- Laeuft als Migrator-Rolle ueber refinery (siehe README.md in diesem
-- Verzeichnis). Idempotent, damit ein bestehendes Volume denselben Lauf
-- uebersteht wie ein leeres.

CREATE TABLE IF NOT EXISTS calculations (
    id BIGSERIAL PRIMARY KEY,
    calculation_id UUID NOT NULL UNIQUE,
    operand_a NUMERIC(24, 10) NOT NULL,
    operator VARCHAR(1) NOT NULL CHECK (operator IN ('+', '-', '*', '/')),
    operand_b NUMERIC(24, 10) NOT NULL,
    result NUMERIC(36, 10) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_no_div_zero CHECK (NOT (operator = '/' AND operand_b = 0))
);

-- owner_sub ist der autoritative Subjekt-Claim, owner_name dient nur der
-- Anzeige, status unterscheidet done, error und timeout (ADR-002
-- Entscheidung 8). Kein DEFAULT fuer owner_sub und status: ein Insert ohne
-- diese Werte soll scheitern, statt still einen falschen Eigentuemer oder
-- Status zu schreiben.
ALTER TABLE calculations ADD COLUMN IF NOT EXISTS owner_sub TEXT;
ALTER TABLE calculations ADD COLUMN IF NOT EXISTS owner_name TEXT;
ALTER TABLE calculations ADD COLUMN IF NOT EXISTS status TEXT;

UPDATE calculations SET status = 'done' WHERE status IS NULL;

ALTER TABLE calculations ALTER COLUMN status SET NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'chk_calculations_status'
          AND conrelid = 'public.calculations'::regclass
    ) THEN
        ALTER TABLE calculations
            ADD CONSTRAINT chk_calculations_status
            CHECK (status IN ('done', 'error', 'timeout'));
    END IF;
END
$$;
