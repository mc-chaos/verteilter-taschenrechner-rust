# services/db/queries/

Wiederverwendbare Abfrage-Dateien fuer die Anzeige- und
Retention-Algorithmen aus `docs/design-auth.md` Abschnitt 10 und
`docs/fine-concept-auth.md` Abschnitt 11.3. Sie sind kein Anwendungscode:
Frontend und Backend binden dieselben Abfragen als Parameter ein.

| Datei | Rolle | Zweck |
|---|---|---|
| `history_user.sql` | `user` | neueste 10 eigene Eintraege |
| `history_admin.sql` | `admin` | Union der neuesten 10 je Nutzer, max. 30 |
| `retention_user.sql` | `user` | Trim auf 10 mit Advisory-Lock |

`$owner_sub` (bzw. `:'owner_sub'` in psql) ist immer der serverseitig aus
dem Token ermittelte `sub`-Claim, nie eine Client-Eingabe. Die Rolle kommt
aus dem Token; sie steht nicht in `calculations`.
