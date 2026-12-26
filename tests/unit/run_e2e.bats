#!/usr/bin/env bats
# Linting: shellcheck tests/unit/run_e2e.bats
# Testing: bats tests/unit/run_e2e.bats
# Frameworks: bats, git
#
# TASK-8 (M7): Verhalten von scripts/run-e2e.sh.
# Vertrag: docs/SPECS.md §9 (Stack starten, Playwright ausführen, per EXIT-Trap
# inklusive Volumes abbauen; `--keep-up` lässt den Stack stehen) und
# docs/testing.md (End-to-End über den gestarteten Stack, Collector muss
# angenommene Signale melden).
#
# Verhaltenstest ohne echte Container: stack-up.sh, stack-down.sh,
# podman-compose, curl, npm, npx und sleep sind Stubs. stack-up/stack-down liegen als Dateien unter der
# kopierten Git-Wurzel (das Skript ruft sie über ihren Pfad, nicht über PATH),
# die übrigen über PATH. Jeder Stub protokolliert in CALL_LOG, damit die
# Reihenfolge prüfbar ist.

setup() {
  load compose_helpers
  setup_compose_paths

  TMPBASE="$ROOT/tmp"
  mkdir -p "$TMPBASE"
  FAKE="$(mktemp -d "$TMPBASE/run-e2e.XXXXXX")"
  STUB_BIN="$FAKE/bin"
  CALL_LOG="$FAKE/calls.log"
  CURL_COUNT="$FAKE/curl.count"
  export CALL_LOG CURL_COUNT
  : >"$CALL_LOG"
  mkdir -p "$STUB_BIN" "$FAKE/scripts" "$FAKE/config" \
    "$FAKE/tests/e2e/node_modules/@playwright/test" "$FAKE/tmp/playwright-browsers"

  # Eigene Git-Wurzel, damit run-e2e.sh seine Pfade in der Kopie auflöst.
  git init -q "$FAKE"
  cp "$ROOT/scripts/run-e2e.sh" "$FAKE/scripts/run-e2e.sh"

  # Zehn Pflichtwerte der E2E-Abnahme (scripts/run-e2e.sh:
  # require_e2e_secrets), alle mit Dummy-Inhalt.
  cat >"$FAKE/config/local-secrets.conf" <<'CONF'
WEBUI_PORT=8080
RAUTHY_ADMIN_EMAIL=admin@example.invalid
RAUTHY_USER1_EMAIL=user1@example.invalid
RAUTHY_USER2_EMAIL=user2@example.invalid
OIDC_ISSUER=https://localhost:8080/auth/v1/
OIDC_CLIENT_ID_BACKEND=backend
OIDC_AUDIENCE_BACKEND=backend-audience
CONF
  # Passwoerter und Client-Secret getrennt vom Namen (pre-commit-Secret-Scan).
  printf 'RAUTHY_%s_PASSWORD=%s\n' \
    ADMIN admin-dummy USER1 user1-dummy USER2 user2-dummy \
    >>"$FAKE/config/local-secrets.conf"
  printf 'OIDC_CLIENT_SECRET_%s=%s\n' BACKEND backend-dummy \
    >>"$FAKE/config/local-secrets.conf"
  # Abhängigkeiten und Browser gelten als vorhanden: kein npm/npx-Install.
  : >"$FAKE/tmp/playwright-browsers/marker"

  local tool
  for tool in stack-up stack-down; do
    cat >"$FAKE/scripts/$tool.sh" <<'SH'
#!/usr/bin/env bash
printf '%s %s\n' "$(basename "$0")" "$*" >>"${CALL_LOG:?}"
exit 0
SH
    chmod +x "$FAKE/scripts/$tool.sh"
  done

  # curl liefert ein Health-JSON. Bis COLLECTOR_READY_AFTER Aufrufe ist der
  # Collector nicht bereit; danach schon.
  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
count=$(( $(cat "${CURL_COUNT:?}" 2>/dev/null || echo 0) + 1 ))
echo "$count" >"$CURL_COUNT"
echo "curl $count" >>"$CALL_LOG"
# Health-URL protokollieren (letztes Argument), damit der Default-Port
# pruefbar ist. Eigenes Praefix, damit "^curl"-Zaehlungen unberuehrt bleiben.
printf 'health-url %s\n' "${@: -1}" >>"$CALL_LOG"
if [ "$count" -le "${COLLECTOR_READY_AFTER:-0}" ]; then
  echo '{"status":"ok","db":"ok","mq":"ok","collector_healthy":false,"accepted_spans":0,"failed_spans":0,"accepted_metric_points":0,"accepted_log_records":0}'
else
  echo '{"status":"ok","db":"ok","mq":"ok","collector_healthy":true,"accepted_spans":0,"failed_spans":0,"accepted_metric_points":0,"accepted_log_records":0}'
fi
exit 0
SH
  chmod +x "$STUB_BIN/curl"

  cat >"$STUB_BIN/npx" <<'SH'
#!/usr/bin/env bash
echo "npx $*" >>"${CALL_LOG:?}"
# Zustand der CA-Root beim Suite-Start protokollieren: tls.spec.ts prueft die
# TLS-Kette strikt und braucht NODE_EXTRA_CA_CERTS auf eine existierende Datei.
ca="${NODE_EXTRA_CA_CERTS:-}"
if [ -n "$ca" ] && [ -s "$ca" ]; then ca_state=vorhanden; else ca_state=fehlt; fi
printf 'npx-env NODE_EXTRA_CA_CERTS=%s %s\n' "$ca" "$ca_state" >>"${CALL_LOG:?}"
printf 'npx-env E2E_BASE_URL=%s\n' "${E2E_BASE_URL:-}" >>"${CALL_LOG:?}"
if [ "${NPX_SIGNAL_INT:-0}" = 1 ]; then
  kill -INT "$PPID"
fi
exit "${NPX_EXIT:-0}"
SH
  chmod +x "$STUB_BIN/npx"

  for tool in npm sleep; do
    printf '#!/usr/bin/env bash\nexit 0\n' >"$STUB_BIN/$tool"
    chmod +x "$STUB_BIN/$tool"
  done

  # podman-compose liefert den step-ca-Root. Der gestubbte curl prueft den
  # Inhalt nicht, aber run-e2e.sh bricht bei einer leeren Datei ab; deshalb
  # gibt der Stub ein nicht-leeres Test-PEM aus.
  cat >"$STUB_BIN/podman-compose" <<'SH'
#!/usr/bin/env bash
printf 'podman-compose %s\n' "$*" >>"${CALL_LOG:?}"
case " $* " in
  *" exec -T step-ca cat /home/step/certs/root_ca.crt "*)
    printf -- '-----BEGIN CERTIFICATE-----\nMIIBdummy\n-----END CERTIFICATE-----\n'
    ;;
esac
exit 0
SH
  chmod +x "$STUB_BIN/podman-compose"
}

teardown() {
  rm -rf "$FAKE"
}

# Anzahl der protokollierten Aufrufe eines Stubs.
call_count() {
  [ -f "$CALL_LOG" ] || { echo 0; return 0; }
  grep -c "^$1" "$CALL_LOG" || true
}

# Zeilennummer des ersten Aufrufs eines Stubs (0, wenn keiner).
call_line() {
  grep -n "^$1" "$CALL_LOG" | head -1 | cut -d: -f1
}

@test "M7: --keep-up lässt Stack und Volumes stehen (kein Teardown)" {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh" --keep-up
  [ "$status" -eq 0 ] || { fail "--keep-up endete mit $status: $output"; return 1; }
  grep -qF 'Stack bleibt stehen' <<<"$output" \
    || { fail "--keep-up meldet das Stehenlassen nicht: $output"; return 1; }
  # Nur das Abräumen vor dem Start, kein Abbau nach dem Lauf.
  [ "$(call_count stack-down)" -eq 1 ] \
    || { fail "Erwartet 1 stack-down (vor dem Start), war: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: ohne --keep-up baut der EXIT-Trap inklusive Volumes ab" {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  # Vor dem Start und nach dem Lauf.
  [ "$(call_count stack-down)" -eq 2 ] \
    || { fail "Erwartet 2 stack-down, war: $(cat "$CALL_LOG")"; return 1; }
  [ "$(grep '^stack-down' "$CALL_LOG" | tail -1)" = "stack-down.sh --volumes" ] \
    || { fail "Der Teardown räumt nicht mit --volumes ab: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: vor dem Start wird inklusive Volumes abgeräumt" {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  [ "$(head -1 "$CALL_LOG")" = "stack-down.sh --volumes" ] \
    || { fail "Erster Aufruf ist kein stack-down --volumes: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: Fehler der E2E-Suite wird weitergegeben, Teardown läuft trotzdem" {
  run env PATH="$STUB_BIN:$PATH" NPX_EXIT=7 bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 7 ] \
    || { fail "Exit-Code der Suite (7) wurde nicht weitergegeben, war $status"; return 1; }
  local npx_line down_line
  npx_line="$(call_line npx)"
  down_line="$(grep -n '^stack-down' "$CALL_LOG" | tail -1 | cut -d: -f1)"
  [ -n "$npx_line" ] && [ -n "$down_line" ] && [ "$down_line" -gt "$npx_line" ] \
    || { fail "Teardown lief nicht nach der Suite: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: doppeltes Abräumen nach Unterbrechung wird vermieden" {
  run env PATH="$STUB_BIN:$PATH" NPX_SIGNAL_INT=1 bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 130 ] \
    || { fail "Unterbrochener Lauf muss 130 liefern, war $status"; return 1; }
  # Abräumen vor dem Start plus genau ein Teardown, kein zweites.
  [ "$(call_count stack-down)" -eq 2 ] \
    || { fail "Teardown lief mehr als einmal: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: run-e2e.sh wartet vor der E2E-Suite auf Collector-Bereitschaft" {
  run env PATH="$STUB_BIN:$PATH" COLLECTOR_READY_AFTER=1 bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  # Der Collector meldet sich erst beim zweiten Health-Abruf bereit.
  [ "$(call_count curl)" -ge 2 ] \
    || { fail "Health wurde nur $(call_count curl)× abgefragt; die Collector-Bereitschaft wird nicht abgewartet: $(cat "$CALL_LOG")"; return 1; }
  local npx_line curl_line
  npx_line="$(call_line npx)"
  curl_line="$(grep -n '^curl' "$CALL_LOG" | tail -1 | cut -d: -f1)"
  [ -n "$npx_line" ] && [ "$npx_line" -gt "$curl_line" ] \
    || { fail "Die E2E-Suite startet, bevor der Collector bereit ist: $(cat "$CALL_LOG")"; return 1; }
  # Der step-ca-Root wird per exec aus dem Container gelesen (kein
  # --insecure) und vor der ersten Health-Abfrage, die ihn als --cacert braucht.
  grep -qF 'exec -T step-ca cat /home/step/certs/root_ca.crt' "$CALL_LOG" \
    || { fail "Der step-ca-Root wird nicht per exec gelesen: $(cat "$CALL_LOG")"; return 1; }
  local ca_line first_curl_line
  ca_line="$(call_line podman-compose)"
  first_curl_line="$(grep -n '^curl' "$CALL_LOG" | head -1 | cut -d: -f1)"
  [ -n "$ca_line" ] && [ -n "$first_curl_line" ] && [ "$ca_line" -lt "$first_curl_line" ] \
    || { fail "Der step-ca-Root wird nicht vor der Health-Abfrage gelesen: $(cat "$CALL_LOG")"; return 1; }
}

@test "M11: die step-ca-Root liegt bis zur Suite und wird im EXIT-Trap geloescht" {
  # NODE_EXTRA_CA_CERTS aus der Umgebung entfernen: der beobachtete Wert darf
  # nur aus run-e2e.sh stammen.
  run env -u NODE_EXTRA_CA_CERTS PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  # Die Suite startet mit der gelesenen Root als NODE_EXTRA_CA_CERTS, und die
  # Datei existiert zu diesem Zeitpunkt noch (sonst kann tls.spec.ts die
  # TLS-Kette nicht strikt pruefen).
  local ca="$FAKE/tmp/step-ca-root.crt"
  grep -qF "npx-env NODE_EXTRA_CA_CERTS=$ca vorhanden" "$CALL_LOG" \
    || { fail "Suite ohne vorhandene CA-Root in NODE_EXTRA_CA_CERTS: $(cat "$CALL_LOG")"; return 1; }
  # Nach dem Lauf hat der EXIT-Trap die Datei geloescht.
  [ ! -e "$ca" ] \
    || { fail "EXIT-Trap loescht die CA-Root nicht: $ca"; return 1; }
}

@test "M7: fehlende Pflichtwerte brechen vor der Suite mit Namensliste ab" {
  # Zwei Pflichtwerte entfernen: Login- und Backend-API-Wert. Ohne sie wäre
  # die Abnahme nicht aussagekräftig (stiller Skip wäre falsches Grün).
  sed -i '/^OIDC_CLIENT_SECRET_BACKEND=/d; /^RAUTHY_USER2_PASSWORD=/d' \
    "$FAKE/config/local-secrets.conf"
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -ne 0 ] \
    || { fail "Lauf ohne Pflichtwerte endete erfolgreich: $output"; return 1; }
  grep -qF 'Pflichtwerte' <<<"$output" \
    || { fail "Abbruch ist nicht als Pflichtwert-Fehler erkennbar: $output"; return 1; }
  local name
  for name in OIDC_CLIENT_SECRET_BACKEND RAUTHY_USER2_PASSWORD; do
    grep -qF "$name" <<<"$output" \
      || { fail "Die Namensliste nennt $name nicht: $output"; return 1; }
  done
  # Die E2E-Suite startet nicht.
  [ "$(call_count npx)" -eq 0 ] \
    || { fail "E2E-Suite wurde trotz fehlender Pflichtwerte gestartet: $(cat "$CALL_LOG")"; return 1; }
}

@test "M7: gehaltene Sperre bricht ab, ohne fremden Stack abzubauen oder die Suite zu starten" {
  # Ein paralleler Lauf hält die gemeinsame Sperre.
  local lock="$FAKE/tmp/run-e2e.lock"
  exec 8>"$lock"
  flock --nonblock 8 \
    || { fail "Test konnte die Sperre nicht halten: $lock"; return 1; }

  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  local status_of_run="$status" output_of_run="$output"

  flock --unlock 8
  exec 8>&-

  [ "$status_of_run" -ne 0 ] \
    || { fail "Lauf mit gehaltener Sperre endete erfolgreich (0): $output_of_run"; return 1; }
  grep -qF 'FEHLER: Es laeuft bereits ein E2E-Lauf' <<<"$output_of_run" \
    || { fail "Abbruch meldet die Sperre nicht klar: $output_of_run"; return 1; }
  # Kein Abbau eines fremden Stacks und kein Start der Suite.
  [ "$(call_count stack-down)" -eq 0 ] \
    || { fail "Fremder Stack wurde abgebaut: $(cat "$CALL_LOG")"; return 1; }
  [ "$(call_count stack-up)" -eq 0 ] \
    || { fail "Stack wurde trotz Sperre aufgebaut: $(cat "$CALL_LOG")"; return 1; }
  [ "$(call_count npx)" -eq 0 ] \
    || { fail "E2E-Suite wurde trotz Sperre gestartet: $(cat "$CALL_LOG")"; return 1; }
}

@test "TASK-91: ohne WEBUI_PORT in der Konfiguration gilt Default 8140 (TLS)" {
  # Der Port-Eintrag fehlt in der lokalen Konfiguration: run-e2e.sh muss den
  # dokumentierten Stack-Default 8140 (Port-Block 8140-8149) nutzen, nicht den
  # alten Default 8443. TLS (https) bleibt Pflicht.
  sed -i '/^WEBUI_PORT=/d' "$FAKE/config/local-secrets.conf"
  run env -u WEBUI_PORT PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-e2e.sh"
  [ "$status" -eq 0 ] || { fail "Lauf endete mit $status: $output"; return 1; }
  # Die Health-Pruefung laeuft gegen den Default-Port der WebUI.
  grep -qF 'health-url https://localhost:8140/api/health' "$CALL_LOG" \
    || { fail "Health-Pruefung nutzt nicht https://localhost:8140/api/health: $(cat "$CALL_LOG")"; return 1; }
  # Die Playwright-Suite startet mit derselben Basis-URL (https, Port 8140).
  grep -qF 'npx-env E2E_BASE_URL=https://localhost:8140' "$CALL_LOG" \
    || { fail "E2E-Suite startet nicht mit E2E_BASE_URL=https://localhost:8140: $(cat "$CALL_LOG")"; return 1; }
}
