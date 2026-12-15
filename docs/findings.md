# Findings-Inventar (AC5)

[README.md](../README.md) → [docs/index.md](index.md) →
**findings.md**

Dieses Inventar erfüllt `TASK-11.5.1` unter dem Epic `TASK-11.5`
(AC5 aus `TASK-11`: keine offenen Hinweise, Prüfpunkte
oder Findings). Es listet jeden dokumentierten offenen
Punkt aus Backlog-Kommentaren, `docs/*.md`, `README.md`,
`CHANGELOG.md` und Code-Kommentaren mit Fundstelle,
Kurzbeschreibung, Kategorie, Rolle und Maßnahme.
Die Abarbeitung der offenen Einträge ist `TASK-11.5.2`.

## Methode und Grenzen

- Durchsucht wurden `backlog/tasks/*.md` (alle
  Gate-Voten, besonders „nicht blockierend"-Hinweise),
  `docs/*.md`, `README.md`, `CHANGELOG.md`,
  `podman-compose.yml`, `.github/workflows/ci.yml`
  und der Projektcode unter `crates/`, `services/`,
  `tests/` und `scripts/`.
- Code-Suche nach `TODO`, `FIXME`, `XXX` und `HACK`
  ergab keinen Treffer im Projektcode. Treffer in
  `.agents/` (vendored Skills) und `tests/e2e/`
  `node_modules/` (Drittpartei) sind kein
  Projektbefund und hier nicht inventarisiert.
- Jeder Eintrag steht in genau einer Kategorie:
  `BEHOBEN` (durch Nachweis geschlossen),
  `ENTSCHEIDUNG` (bewusst akzeptiert; mit
  Begründung als geschlossen geführt) oder
  `OFFEN` (mit Fix-Auftrag für `TASK-11.5.2`).
- Ein `ENTSCHEIDUNG`-Eintrag gilt nur dann als
  geschlossen, wenn die Begründung im Abnahme-
  kontext akzeptiert wird. `OFFEN` bleibt offen,
  bis die Maßnahme umgesetzt und geprüft ist.

## Zusammenfassung

| Kategorie | Einträge | IDs |
|---|---|---|
| BEHOBEN | 27 | F-01 bis F-10, F-25 bis F-28, F-31 bis F-36, F-38 bis F-42, F-45, F-46 |
| ENTSCHEIDUNG | 19 | F-11 bis F-24, F-29, F-30, F-37, F-43, F-44 |
| OFFEN | 0 | – |
| Gesamt | 46 | F-01 bis F-46 |

Stand nach der Dokumentations-Abarbeitung in
`TASK-11.5.2`: F-25 ist behoben (`BASELINE=0` im
Skript, Ist-Befund 0). F-28 ist behoben (die
Skripte arbeiten unter der Git-Wurzel; siehe
die Zeile unten). F-37 ist seit `TASK-24` eine
begründete Entscheidung (Mensch): kein
Signatur-Check; das `@sha256:`-Digest-Pinning
aller Images ist die durchgesetzte
Integritätskontrolle, und das verbleibende
Restrisiko ist für den Referenzbetrieb
benannt und akzeptiert (siehe unten). F-41 ist
behoben: `AGENTS.md` führt `.opencode/` in der
Rolle-Tabelle. F-27 ist behoben: Ankerprüfung im
Link-Check samt 10 Bats-Fällen (siehe unten).
F-29 und F-30 sind seit `TASK-26` begründete
Entscheidungen (siehe unten): die Runner-Ausnahme
statt eines apt-Versions-Pins ist in
`docs/quality.md` dokumentiert. Der Workflow-Header
markierte `ci.yml` damals als inaktive Vorbereitung;
inzwischen ist der Workflow aktiv: Das Projekt liegt
auf GitHub (Remote `upstream`; Pull Request #1 und #2
sind gemergt, `TASK-33.14`). Die früher vorbereitete Datei
`tmp/ci-proposed.yml` existiert nicht mehr; maßgeblich ist
`TASK-26` (die dort dokumentierte Entscheidung), nicht diese
Datei. F-42 ist behoben: Die
AC-Häkchen der acht Done-Eltern-Tasks sind mit
der `backlog`-CLI nachgeführt (Runde zur
F-27-Behebung, Commit `0f723d8` mit
Backlog-Commit). F-43 ist als Entscheidung
geführt: „Concil" ist als Council aus
oh-my-opencode-slim definiert (Kommentar in
`TASK-11.6.1`). F-46 ist behoben: Der
menschliche Testlauf (`TASK-11.7`, Otel-TUI
inkl. TraceID-Prüfung und Screenshots) ist
laut Mensch abgeschlossen („T11.7 : DONE“),
und der Tag `v0.1.0` ist als Entscheidung
(`TASK-25`) gesetzt. Die Council-Freigabe
(AC6) und die abschließende Gesamtabnahme
(`docs/abnahme.md`, Abschnitt „Entscheidung
festhalten“) stehen davon unabhängig weiter
aus.

## BEHOBEN

| ID | Fundstelle | Befund (kurz) | Stand / Maßnahme | Rolle |
|---|---|---|---|---|
| F-01 | `docs/observability.md` (Export-Abschnitte, Zeilen 99–108); `TASK-8`; `TASK-11.3.1.1`; `TASK-11.3.1.2` | Kein OTLP-Export der Rust-Telemetrie | Behoben: Export in `crates/calc-core/src/otlp.rs:168`; Start in `services/backend/src/main.rs:29` und `services/frontend/src/main.rs:34`; Endpunkt per Compose-Env. Doku-Korrektur siehe F-33 | smith |
| F-02 | `TASK-11.3.2.3`; `services/webui/nginx.conf:132` | `stub_status`-Endpunkt für Nginx-Metriken fehlt | Behoben: `location = /nginx_status` mit `stub_status` vorhanden; Netzreichbarkeit über `metrics_net` siehe F-34 | smith |
| F-03 | `TASK-18` Devil-Gate | `limit_req_status 429` und `maxlength` fehlen | Behoben: `services/webui/nginx.conf:66`; `services/webui/index.html:52` und `:78` | smith |
| F-04 | `TASK-13`; `TASK-14:61` | `parse` validiert Bereich/Nachkommastellen noch nicht; Substring-Fehlklassifikation; lange Ganzzahlteile | Behoben: `TASK-14` ist Done; Review-Hinweise laut Task-Kommentar durch roten Test behoben bzw. durch 64-KiB-Limits abgedeckt | smith |
| F-05 | `TASK-1:23`; `docs/PROJECT.md:81` | Vier Scaffold-Dateien untracked | Behoben: alle vier versioniert; Rollen in `TASK-21` und `TASK-22` korrigiert | governance / warden |
| F-06 | `TASK-4:44` | README nennt Remote/PR; `.github/workflows` fehlt; Env-Ausschluss in Ignore-Dateien blockiert | Behoben: lokaler Merge in `README.md`; Workflow vorhanden; `config/local-secrets.conf` in `.dockerignore:16` und `.containerignore:18` | governance / warden |
| F-07 | `TASK-10` Review H1/H4/H9/H10 und Devil B2 | Zähler für Markdownlint falsch; Toolchain-Image nicht gesetzt; leere Dateiliste ohne Fehler; CI als laufend behauptet | Behoben: `MD[0-9]{3}/`-Zähler plus Guard in `scripts/check-markdownlint.sh:62`; `RUST_TOOLCHAIN_IMAGE` in `scripts/cargo.sh:23` und `ci.yml:29`; Exit 1 bei leerer Liste; „inaktive Vorbereitung" in `docs/quality.md:28` | warden / governance |
| F-08 | `TASK-8` Review-Gate | Unbegrenzter Span-Speicher; 4xx als angenommen; OTLP-Abweichung unbenannt | Behoben: Puffer 1024 mit `dropped_spans` (`docs/observability.md:119`); nur 2xx zählt (`CHANGELOG.md`, OTel-Gateway-Eintrag); Abweichung benannt (Export selbst: F-01) | smith / governance |
| F-09 | `TASK-7:44`; `TASK-6:44` | Auflagen zu Socket-Trust, fehlendem Starttest, still verworfenen Relay-Fehlern | Behoben: laut Task-Kommentaren nach Nachbesserung final pass; Relay-Fehler werden gemeldet (`docs/observability.md`). Die damaligen Restpunkte F-35, F-36 und F-39 sind inzwischen behoben (siehe unten) | warden / smith |
| F-10 | `TASK-9:77`; `TASK-9:80` (W5) | H2–H5 der Dokumentationsprüfung offen; Nicht-Ziel Remote/CI vs. M9 ungeklärt | Behoben: H2–H5 laut Review geschlossen; W5 durch „inaktive Vorbereitung" in `docs/PROJECT.md:25` und `docs/SPECS.md:51` geklärt. W1–W6 siehe F-44 | governance |
| F-25 | `scripts/check-markdownlint.sh:16`; Baseline-Lauf | Skript-Baseline von 22 Befunden bei Ist-Befund 0 nicht gesenkt | Behoben: `BASELINE=0` in `scripts/check-markdownlint.sh:16`; alle früheren Befunde behoben (19× MD013 in `CHANGELOG.md`, MD009/MD031 in `docs/SPECS.md`, 1× MD013 in `AGENTS.md`), der Lauf meldet 0 Befunde (`docs/quality.md`, Abschnitt Markdownlint-Baseline). Kein stilles Anheben der Baseline | warden (Skript) |
| F-26 | `TASK-10` Devil/Review H3 | Keine automatisierten Tests für `check-markdownlint.sh` und `check-relative-links.py` | Behoben: `tests/unit/check_markdownlint.bats` (Baseline als Obergrenze, leere Dateiliste, `git ls-files`-Fehler) und `tests/unit/check_relative_links.bats` (gebrochener/gültiger Link, Fragment-/Query-Abtrennung, `.agents/`-Ausschluss) vorhanden | prover |
| F-27 | `docs/quality.md` (Abschnitt „Link-Check“); `TASK-10` H8 | Link-Checker prüft keine Anker; Regex-Randfälle teils ungetestet | Behoben: `scripts/check-relative-links.py` prüft `datei#anker` gegen die Überschriften-Slugs des Zieldokuments und deckt `<…>`-Ziele, Link-Titel und Referenzdefinitionen ab; `tests/unit/check_relative_links.bats` besteht aus 10 Fällen, darunter die Gegenprobe (Anker auf `b.md#fehlt` ohne Ankerprüfung grün, mit Prüfung Exit 1). Beschreibung in `docs/quality.md`, Abschnitt Link-Check, nachgezogen | warden (Skript) / prover (Tests) |
| F-28 | `docs/SPECS.md:24`; `scripts/check-markdownlint.sh:28`; `scripts/toggle-otel-debug.sh:25` | System-Temp statt `<git-root>/tmp` in den Skripten | Behoben: `scripts/check-markdownlint.sh` legt sein Arbeitsverzeichnis per `mktemp -d` unter `${GIT_ROOT}/tmp` an (`:29`, Aufräumen per Trap `:33`); `scripts/toggle-otel-debug.sh` setzt `TMPDIR="${GIT_ROOT}/tmp"` (`:25`) und legt seine Datei per `mktemp` darin an (`:92`). Die übrigen Skripte setzen `TMPDIR` ebenfalls unterhalb der (Git- bzw. Haupt-)Wurzel | warden |
| F-31 | `docs/quality.md` (Abschnitt „GitHub CI“); `TASK-10` Review | Zusatzprüfungen als „verbindlich lokal" missverständlich; sie stehen nicht in den Pflichtbefehlen | Behoben: `docs/quality.md` (Abschnitt „GitHub CI“) trennt Pflichtbefehle vor dem Merge von den nur im `lint`-Job enthaltenen, lokal nur manuell auszuführenden Zusatzprüfungen (`check-markdownlint.sh`, `check-relative-links.py`) | governance |
| F-32 | `TASK-11` Kommentare #3/#4; `docs/abnahme.md` (Abschnitte „Voraussetzungen“, Schritt 2 und 3) | `PyYAML` für Bats nicht genannt; `accepted_spans` ohne Warte-/Wiederholungsangabe; „erst bei Interaktion" ungenau | Behoben: PyYAML als Voraussetzung in `docs/abnahme.md` (Abschnitt „Voraussetzungen“); Browser-Export als fire-and-forget nach jedem Request und spätestens nach erster Interaktion präzisiert (`docs/abnahme.md`, Schritt 2); Polling/Wartezeit (etwa 15 s wie im E2E-Test) für den `accepted_spans`-Check ergänzt (`docs/abnahme.md`, Schritt 3) | governance |
| F-33 | `docs/observability.md` (Export-Abschnitte); `docs/concept.md`; `docs/adr-0001-rest-soap-rust-stack.md`; `docs/SPECS.md` (§9) | Doku sagt „kein OTLP-Export", Code exportiert (F-01) | Behoben: Alle Stellen auf den Ist-Zustand korrigiert (Exportweg `crates/calc-core/src/otlp.rs:168`, Start in beiden `main.rs`, Endpunkt per Env/Compose; Beschreibung in `docs/observability.md`, Zeilen 99–108). `CHANGELOG.md` führt den Export als eigenen Eintrag; der ältere Eintrag ist als historisch gekennzeichnet | governance |
| F-34 | `services/webui/nginx.conf:132`; `podman-compose.yml:25`; `services/otel/otel-collector-config.yaml:46` | `nginx_status` ohne Netzweg zum Collector; Receiver nur auskommentiert | Behoben: Receiver `nginx` aktiv (`endpoint: http://webui:8080/nginx_status`); WebUI und Collector teilen das interne `metrics_net` (`172.30.77.0/24`, `podman-compose.yml:25`); `location = /nginx_status` erlaubt nur `allow 172.30.77.0/24` mit `deny all` (`services/webui/nginx.conf:138`) | warden (Compose/OTel) / smith (`nginx.conf`) |
| F-35 | `docs/security.md:58`; `docs/threat-model.md:75` | `pg_hba`-Host-Auth nicht gepinnt (`scram-sha-256`) | Behoben: `POSTGRES_HOST_AUTH_METHOD: "scram-sha-256"` in `podman-compose.yml:166` gesetzt; `tests/unit/compose_stack.bats:156` pinnt den Wert im Test | warden |
| F-36 | `docs/observability.md:121`; `scripts/stack-up.sh:246` | `pg_monitor`-Zugehörigkeit zur Laufzeit nicht geprüft | Behoben: Query in `scripts/stack-up.sh:246` zählt `pg_otel`, Monitor-Rolle und `pg_monitor`-Mitgliedschaft; erwartet die Ausgabe `1\|1\|1`, sonst Abbruch mit Hinweis auf `stack-down.sh --volumes` (`scripts/stack-up.sh:249`) | warden |
| F-38 | `crates/calc-core/src/soap.rs:213`; `TASK-15` Review | `current_field.expect` als Panic-Pfad („Defense-in-depth") | Behoben: Kein `.expect` mehr in `soap.rs`; beide Parser-Zweige melden den Fall als Client-Fault (`let Some(idx) = current_field else { return Err(SoapError::client(...)) }`, `crates/calc-core/src/soap.rs:216` und `:407`) | smith |
| F-39 | `docs/observability.md:142`; `services/frontend/src/main.rs:48` | gRPC-Relay endet bei Connect-Fehler dauerhaft; kein Neustart | Behoben: `run_grpc_relay_with_restart` in `services/frontend/src/otel.rs:168` startet `run_grpc_relay` mit Backoff (250 ms, exponentiell bis 30 s) neu und meldet jeden Fehlschlag; `services/frontend/src/main.rs:50` startet diese Schleife | smith |
| F-40 | `TASK-20` Review-Empfehlung | Kein Bats-Regressionstest für Hook `060-role-write-scope` | Behoben: `tests/unit/role_write_scope.bats` vorhanden (Rolle innerhalb/außerhalb der Schreibhoheit, fehlender `Role:`-Trailer) | prover |
| F-41 | `TASK-22` Review; `docs/workflow.md` (Abschnitt 7, `warden`-Zeile); `AGENTS.md` (Abschnitt 0, `warden`-Zeile); Hook `060-role-write-scope:98` | `.opencode/` fehlte in der Rolle-Tabelle in `AGENTS.md` | Behoben: `AGENTS.md` führt `.opencode/` in der `warden`-Zeile (Zeile 132), übereinstimmend mit `docs/workflow.md` (Abschnitt 7) und Hook `.githooks/hooks/commit-msg/060-role-write-scope:98` | orchestrator (`AGENTS.md`) / governance |
| F-42 | `backlog task list --plain`; Done-Eltern `TASK-11.1`, `TASK-11.1.1`, `TASK-11.1.1.1`, `TASK-11.2`, `TASK-11.2.1`, `TASK-11.3`, `TASK-11.3.1`, `TASK-11.3.2` | AC-Häkchen in Done-Eltern-Tasks ungeprüft | Behoben: AC-Häkchen der genannten Done-Eltern mit der `backlog`-CLI nachgeführt (Runde zur F-27-Behebung, Commit `0f723d8` mit Backlog-Commit); alle acht Eltern-Tasks stehen auf Done mit abgehaktem AC, je begründet durch die Done-Blatt-Tasks | backlog (`fast-generic`) |
| F-45 | `docs/SPECS.md` (§13 und §9); `scripts/cargo.sh:23` | §13 nennt Toolchain-Image und Startbefehl „nicht festgelegt", obwohl beides fixiert ist | Behoben: Beide §13-Einträge gestrichen; Ist-Zustand in `docs/SPECS.md` §9 (Abschlussabsatz, Zeilen 635–641) festgehalten (Image `localhost/calc-rust-toolchain:1.100.1` per Default in `scripts/cargo.sh:23`, Startbefehl `scripts/stack-up.sh`) | governance |
| F-46 | `TASK-11` (AC5–AC7); `TASK-11.7`; `docs/abnahme.md` (Schritt 3, TraceID-Station) | Menschliche Abnahme (AC7 inkl. TraceID-Prüfung in Otel-TUI) offen; Tag `v0.1.0` inzwischen gesetzt (`git tag -l 'v*'` ergibt `v0.1.0`; Entscheidung `TASK-25`) | Behoben: Menschlicher Testlauf (`TASK-11.7`, Otel-TUI inkl. TraceID-Prüfung und Screenshots) laut Mensch abgeschlossen („T11.7 : DONE“); Tag-Entscheid `v0.1.0` gesetzt (`TASK-25`). Die Council-Freigabe (AC6) und die abschließende Gesamtabnahme stehen in `docs/abnahme.md` weiter aus | Mensch / orchestrator |

## ENTSCHEIDUNG

Diese Einträge sind mit Begründung geschlossen.
Eine spätere Änderung braucht einen neuen Task.

| ID | Fundstelle | Befund (kurz) | Begründung / akzeptierter Stand | Rolle |
|---|---|---|---|---|
| F-11 | `docs/security.md:57`; `docs/security-architecture.md:68`; `podman-compose.yml:174` (db-Kommentar) | `db` ohne `cap_drop: [ALL]` | Entry point braucht `CHOWN`/`SETUID`/`SETGID`; `no-new-privileges` gilt; Image gepinnt. Akzeptierte Ausnahme | warden |
| F-12 | `services/otel/otel-collector-config.yaml:29`; `:107`; `docs/threat-model.md:74` | `tls.insecure: true` auf internen Strecken | Nur `core_net` ohne Host-Port; Netzgrenze statt TLS ist dokumentierte Annahme (`docs/security-architecture.md:70`). Akzeptiert | warden |
| F-13 | `docs/pdr-0001-anonymer-dezimalrechner.md:49`; `docs/threat-model.md:28`; `:55`; `:61` | Keine Nutzer-Auth; globaler Verlauf; interne Dienste ohne Token | Produktentscheidung PDR-0001: anonymer Rechner ohne Konten; Schutz über Netztrennung und Eingabelimits. Akzeptiert | governance |
| F-14 | `docs/quality.md:46`; `docs/PROJECT.md:22`; `docs/SPECS.md:47` | Keine laufende CI; Playwright-E2E nicht im Workflow | Damals angenommen als Nicht-Ziel; inzwischen überholt (`TASK-33.14`): Remote `upstream`, Workflow läuft bei Push und Pull Request. E2E braucht weiterhin lokalen Stack und Secrets, die nicht in einen Workflow gehören. Lokale Gates bleiben maßgeblich | warden |
| F-15 | `docs/tools.md:64`; `.gitignore:67`; `TASK-8` | `package-lock.json` nicht versioniert | Hook ordnet Lockfile keiner Rolle zu; lokale Erzeugung dokumentiert. Repro nur über gepinnte Ranges plus lokale Prüfung. Akzeptiert | warden |
| F-16 | `docs/tools.md:52`; `docs/quality.md:60`; `TASK-10` H5 | `markdownlint-cli` nicht in `package.json` | Version im Workflow gepinnt; lokal muss `markdownlint` im `PATH` liegen, sonst Exit 1. Dokumentierte Ausnahme | warden |
| F-17 | `TASK-8` Review; `scripts/run-e2e.sh:32`; `scripts/stack-up.sh:24` | Fester `PROJECT_NAME` | Bewusst fixiert: parallele Läufe teilen Compose-Projekt und Volume; `flock` serialisiert. Fix verhindert Kollisionen. Akzeptiert | warden |
| F-18 | `docs/observability.md:46`; `:127` | `/healthz` und `/otel/**` nicht instrumentiert; Probe-Spans gefiltert | Filter `drop_healthz` ist gewollt; Health-Spans würden Traces verwässern. Akzeptiert | smith / warden |
| F-19 | `docs/quality.md:101`; `docs/SPECS.md:640` | Role-Hook prüft Löschungen nicht; Merge-Commits ohne Pfadprüfung | Dokumentiertes Design des Hooks; Trailer bleibt Pflicht. Akzeptiert | warden |
| F-20 | `docs/quality.md:80`; `scripts/check-relative-links.py:6` | Link-Check schließt `.agents/` aus; `backlog/` ist eingeschlossen | Vendored Fremddateien sind nicht projekteigen; Backlog-Links sollen mitgeprüft werden. Akzeptiert (Ankerprüfung: F-27, inzwischen behoben) | warden |
| F-21 | `docs/SPECS.md` (Abschnitt 13, „Nicht festgelegte Details“); `docs/testing.md:86`; `docs/observability.md:83` | §13-Details nicht festgelegt (Farben, Modulschnitt, Coverage-Schwelle, Metrik-Namen u. a.) | Spezifikation lässt diese Punkte bewusst als freien Gestaltungsraum stehen. Akzeptiert; veraltete Einzelpunkte: F-45 | governance |
| F-22 | `docs/lsp.md:259`; `:226`; `:264` | LSP-Diagnosen sind nur Hinweis; Marksman Einzeldateimodus | Gates und Hooks vor Merge bleiben der Nachweis (`docs/lsp.md:264`). Grenze akzeptiert | governance |
| F-23 | `docs/abnahme.md` (Abschnitt „Nach der Abnahme“) | Kein Tag `v0.1.0` gesetzt (Stand des Inventars) | Tag entscheidet allein der Mensch; autonom kein Tag. Inzwischen entschieden und umgesetzt: Der Tag `v0.1.0` ist gesetzt (`TASK-25`, in `main` enthalten). Der menschliche Testlauf (`TASK-11.7`) ist inzwischen abgeschlossen (F-46, jetzt BEHOBEN); die abschließende Gesamtabnahme steht weiter aus | orchestrator |
| F-24 | `docs/threat-model.md:15`; `:25`; `:35`; `:41`; `:46`; `:49` | Übrige Restgrenzen (Loopback-Port, Klartext intern, keine Worker-Fairness, TTY-Sichtbarkeit) | Host und Loopback sind vertraute Annahme des Modells; übrige Reste sind benannt und für den Referenzbetrieb akzeptiert | warden / governance |
| F-29 | `.github/workflows/ci.yml:20`; `:59`; `:88`; `:104`; `TASK-10` H6 | `apt`-Pakete im CI-Workflow ungepinnt | Entscheidung (`TASK-26`): Runner-Ausnahme statt Versions-Pin — die per `apt-get` installierten Pakete folgen dem gepinnten Runner-Image `ubuntu-24.04`, dessen Paketstand sich mit jedem Image-Update ändert; ein Pin auf eine konkrete apt-Version wäre nicht prüfbar und würde bei der nächsten Runner-Aktualisierung brechen. Begründet im Header-Kommentar in `.github/workflows/ci.yml` und in `docs/quality.md` (Abschnitt GitHub CI) dokumentiert | warden |
| F-30 | `.github/workflows/ci.yml:15`; `TASK-10` Devil | Workflow-Header nennt Inaktivität nicht | Entscheidung (`TASK-26`): Der Workflow-Header markierte `ci.yml` damals als inaktive Vorbereitung. Inzwischen überholt (`TASK-33.14`): Der Header in `ci.yml` führt den Workflow als aktiv (Remote `upstream`, Pull Request #1 und #2 gemergt); die lokalen Gates bleiben die verbindliche Prüfung (siehe auch `docs/quality.md`, Abschnitt GitHub CI) | warden |
| F-37 | `docs/threat-model.md:68`; `services/{db,backend,frontend,webui}/Containerfile`; `podman-compose.yml:191`, `:219`, `:249`; `TASK-18` Review | Kein Signatur-Check für die Images | Entscheidung (`TASK-24`, Mensch): Kein Signatur-Check einführen. Alle Container-Images sind per `@sha256:`-Digest gepinnt (alle `FROM`-Zeilen der Containerfiles `services/db`, `services/backend`, `services/frontend`, `services/webui` sowie die Compose-Images für Redis, Collector und `oteltui` in `podman-compose.yml`); das Digest-Pinning ist die durchgesetzte Integritätskontrolle. Ein Signatur-Check würde eine Signatur-Infrastruktur (Trust Root, `cosign`/policy-controller, Netz für Rekor) voraussetzen, die dieses Referenzprojekt nicht betreibt; für den Referenzbetrieb ist das Restrisiko benannt und akzeptiert | warden |
| F-43 | `TASK-11.6.1` (Kommentar) | „Concil" nicht definiert; Bewertung blockiert | Entscheidung: Definition festgelegt — „Concil" bezeichnet das Council aus oh-my-opencode-slim (Bewertung wird per Keyword aufgerufen); die Durchführung der Bewertung ist ein menschlicher Schritt in `TASK-11.6`/`TASK-11.6.1` (Assignee Mensch) | orchestrator (Entscheidung Mensch) |
| F-44 | `TASK-9:80` | W1–W6-Zuordnung nicht durch Repository belegbar | Nicht belegbar (Recherche in `docs/`, `backlog/tasks/`, `README.md`, `CHANGELOG.md` und Git-Historie): Die Bezeichnungen W1–W6 kommen nur im historischen Review-Kommentar in `TASK-9:80` vor, dort ist allein W5 glossiert (Nicht-Ziel Remote/CI vs. M9); eine Definition der Zuordnung existiert im Repository nicht. Keine Dokumentationsaussage stützt sich auf W1–W6, und das Review bestätigt die Zuordnung ausdrücklich nicht. Akzeptiert wird nur dieser dokumentierte Nicht-Nachweis; eine Bestätigung der Zuordnung wird nicht behauptet | governance |

## OFFEN

Keine Einträge. Alle 46 Einträge sind als
`BEHOBEN` (27) oder begründet als
`ENTSCHEIDUNG` (19) geschlossen.

## Hinweise zur Abnahme

- AC5 („keine offenen Hinweise") ist erst erfüllt,
  wenn alle verbliebenen `OFFEN`-Einträge durch
  Umsetzung geschlossen sind oder je Eintrag eine
  begründete `ENTSCHEIDUNG` an ihre Stelle tritt.
- Das ursprüngliche Inventar schloss selbst keinen
  `OFFEN`-Eintrag. `TASK-11.5.2` trägt den Stand je
  Eintrag hier nach (BEHOBEN, ENTSCHEIDUNG oder
  weiterhin OFFEN mit Restmaßnahme).
- Neue Funde während der Abarbeitung werden hier
  als neue F-Nummern ergänzt, nicht still gestrichen.
