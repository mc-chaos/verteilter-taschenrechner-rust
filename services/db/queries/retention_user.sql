-- Retention: nur die neuesten 10 je Eigentuemer behalten, nur fuer die
-- Rolle user; admin bleibt ungetrimmt (PDR-002 D4, ADR-002 Entscheidung 9).
--
-- Der Aufrufer (Backend) kennt die Rolle aus dem Token. Die Rolle steht
-- nicht in calculations. :owner_sub ist der sub-Claim, nie eine
-- Client-Eingabe. Als eigene Transaktion ausfuehren (BEGIN/COMMIT unten),
-- nicht in --single-transaction einbetten.
--
-- Die Schluesselwahl des Advisory-Locks ist im Feinkonzept offen
-- (design-auth.md Abschnitt 12). Hier als Vorschlag:
-- hashtextextended(owner_sub, 0) -- stabil je Eigentuemer, kollisionstolerant
-- genug fuer den Einzel-Insert.
BEGIN;

SELECT pg_advisory_xact_lock(hashtextextended(:'owner_sub', 0));

DELETE FROM calculations
WHERE owner_sub = :'owner_sub'
  AND id IN (
      SELECT id
      FROM (
          SELECT id,
                 ROW_NUMBER() OVER (
                     PARTITION BY owner_sub
                     ORDER BY created_at DESC, id DESC
                 ) AS rn
          FROM calculations
          WHERE owner_sub = :'owner_sub'
      ) AS ranked
      WHERE rn > 10
  );

COMMIT;
