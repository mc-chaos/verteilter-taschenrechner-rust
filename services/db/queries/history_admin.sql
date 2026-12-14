-- Rolle admin: Union der neuesten 10 je Nutzer, hoechstens 30 Zeilen.
-- Nur Anzeige; die Retention bleibt davon unberuehrt (PDR-002 D2,
-- design-auth.md Abschnitt 10).
SELECT id, owner_sub, owner_name, status, created_at
FROM (
    SELECT *,
           ROW_NUMBER() OVER (
               PARTITION BY owner_sub
               ORDER BY created_at DESC, id DESC
           ) AS rn
    FROM calculations
) AS ranked
WHERE rn <= 10
ORDER BY created_at DESC, id DESC
LIMIT 30;
