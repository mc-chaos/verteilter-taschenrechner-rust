# config/

## Responsibility

Zentrale Konfigurationsquelle des lokalen Container-Stacks. Der Ordner
liefert die Umgebungsvariablen-Vorlage, aus der die Laufzeitwerte für
Datenbank, Redis-Broker, OpenTelemetry und die Host-Ports kommen.
Versioniert ist ausschließlich `env-template` mit Platzhaltern; die
ausgefüllten Werte liegen in `local-secrets.conf` und sind gitignored.

## Design

Zwei-Dateien-Muster als Trennung von Vorlage und Geheimnis:

- `env-template` ist die versionierte Vorlage. Sie dokumentiert je
  Variable in einem Kommentar Zweck und erwarteten Wert und enthält nur
  Platzhalter der Form `<NAME>`, nie einen echten Wert.
- `local-secrets.conf` ist die lokale Kopie mit echten Werten. Sie steht
  in `.gitignore` und wird niemals committet.

Die Variablen gruppieren sich in:

- Host-Bindung: Loopback-Adresse und einziger exponierter WebUI-Port.
- PostgreSQL: Benutzer, Passwort und Datenbankname der Anwendung.
- OpenTelemetry: Least-Privilege-Monitoring-Rolle des Collectors.
- Redis: Passwort des Stream-Brokers (mq).

Kein Wert ist im Repository hinterlegt; die Vorlage bleibt geheimnisfrei.

## Flow

1. Eine Entwicklerin kopiert `env-template` nach `local-secrets.conf`.
2. Sie ersetzt alle Platzhalter durch lokale Werte. Die Datei bleibt
   unversioniert.
3. Beim Start lädt `podman-compose` die Umgebung und interpoliert die
   Variablen in die Service-Definitionen. Fehlt eine Pflichtvariable,
   bricht der Start mit einer deutschen Fehlermeldung ab (`:?`-Syntax).
4. Die Container erhalten die Werte ausschließlich zur Laufzeit über
   `environment`; nichts davon landet im Image oder im Repo.

## Integration

`podman-compose.yml` ist der Hauptkonsument:

- `webui` nutzt Loopback-Adresse und WebUI-Port für das Host-Port-Mapping.
- `frontend` und `backend` bauen daraus die Datenbank- und Redis-URLs.
- `db` bekommt die PostgreSQL-Zugangsdaten und die OTel-Monitoring-Rolle.
- `mq` bekommt das Redis-Passwort für `requirepass`.
- `otel-collector` bekommt die Monitoring-Zugangsdaten und das
  Redis-Passwort.

Die Dienste lesen die Werte nur über ihre Umgebung. Die Secrets-Regel
lautet: nur `env-template` wird versioniert, `local-secrets.conf` nie.
