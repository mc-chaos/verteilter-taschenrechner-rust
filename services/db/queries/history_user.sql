-- Rolle user: die neuesten 10 eigenen Eintraege (PDR-002 D2,
-- design-auth.md Abschnitt 10).
--
-- :owner_sub ist der serverseitig aus dem Token ermittelte sub-Claim, nie
-- eine Client-Eingabe. Als Bind-Parameter ausfuehren, nicht als
-- String-Verkettung. Bei psql: -v owner_sub=<sub>.
SELECT id, calculation_id, operand_a, operator, operand_b, result,
       status, owner_sub, owner_name, created_at
FROM calculations
WHERE owner_sub = :'owner_sub'
ORDER BY created_at DESC, id DESC
LIMIT 10;
