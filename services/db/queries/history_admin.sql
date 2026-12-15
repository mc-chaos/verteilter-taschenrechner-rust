-- Rolle admin: Union der neuesten 10 je Nutzer, hoechstens 30 Zeilen.
-- Nur Anzeige; die Retention bleibt davon unberuehrt (PDR-002 D2,
-- design-auth.md Abschnitt 10).
--
-- $1 ist der serverseitig aus dem Token ermittelte sub-Claim des Admins, nie
-- eine Client-Eingabe. Fremde timeout-Eintraege werden ausgefiltert, weil der
-- Einzelabruf sie ebenfalls verweigert (docs/SPECS.md §15, FR-06); eigene
-- Eintraege bleiben sichtbar.
--
-- Die Sichtbarkeitsregel steht bewusst VOR dem Ranking: Nach dem Ranking
-- belegen fremde timeout-Eintraege einen der 10 Plaetze je Nutzer und
-- verdraengen aeltere lesbare Eintraege. So zaehlt das Ranking genau die
-- lesbare Union (PDR-002 D2/D3).
SELECT calculation_id::text,
       trim_scale(operand_a)::text AS operand_a,
       operator,
       trim_scale(operand_b)::text AS operand_b,
       trim_scale(result)::text AS result,
       to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
FROM (
    SELECT *,
           ROW_NUMBER() OVER (
               PARTITION BY owner_sub
               ORDER BY created_at DESC, id DESC
           ) AS rn
    FROM calculations
    WHERE owner_sub = $1 OR status <> 'timeout'
) AS ranked
WHERE rn <= 10
ORDER BY ranked.created_at DESC, ranked.id DESC
LIMIT 30;
