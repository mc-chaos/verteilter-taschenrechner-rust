#!/usr/bin/env bats
# Linting: shellcheck tests/unit/run_robot_diagnostics.bats
# Testing: bats tests/unit/run_robot_diagnostics.bats
# Frameworks: bats, git, python3 (pyyaml)
#
# TASK-98 (RUND-2026-12-28-GH-CHECK): Diagnose fuer die Robot-Auth-Abnahme.
# Soll (Warden implementiert scripts/run-robot.sh und .github/workflows/ci.yml):
# 1. Scheitert die Robot-Suite, sammelt run-robot.sh VOR dem Stack-Abbau
#    Container-Logs der kritischen Services (mindestens backend und frontend)
#    per `podman-compose ... logs` und legt sie unterhalb der Git-Wurzel in
#    reports/robot/ ab (damit ein CI-Artefakt-Pfad Reports und Logs abdeckt).
# 2. Ein Fehler beim Log-Sammeln aendert den Exit-Code der Suite nicht und
#    verhindert den Teardown nicht (Fehlerfall toleriert).
# 3. Der CI-Job robot-auth laedt nach dem Lauf bei Fehlschlag die Artefakte
#    unter reports/robot hoch (actions/upload-artifact, if: failure()/always()).
#
# Verhaltenstest ohne echte Container: stack-up/stack-down, podman-compose,
# curl, node, python3 und die robot/rfbrowser-Binaries sind Stubs (Muster:
# run_e2e.bats). Jeder Stub protokolliert in CALL_LOG, damit die Reihenfolge
# pruefbar ist. Der podman-compose-Stub gibt je Service eine eindeutige
# CONTAINER-LOG-Marke aus; ohne Service-Filter fuer alle kritischen Services.

setup() {
  load compose_helpers
  setup_compose_paths

  TMPBASE="$ROOT/tmp"
  mkdir -p "$TMPBASE"
  FAKE="$(mktemp -d "$TMPBASE/run-robot-diag.XXXXXX")"
  STUB_BIN="$FAKE/bin"
  CALL_LOG="$FAKE/calls.log"
  export CALL_LOG
  : >"$CALL_LOG"
  mkdir -p "$STUB_BIN" "$FAKE/scripts" "$FAKE/config" \
    "$FAKE/tmp/robot-venv/bin" "$FAKE/tmp/robot-browsers"

  # Eigene Git-Wurzel, damit run-robot.sh seine Pfade in der Kopie aufloest.
  git init -q "$FAKE"
  cp "$ROOT/scripts/run-robot.sh" "$FAKE/scripts/run-robot.sh"

  # Pflichtwerte der Auth-Abnahme (load_robot_secrets/require_robot_secrets).
  cat >"$FAKE/config/local-secrets.conf" <<'CONF'
WEBUI_PORT=8140
RAUTHY_USER1_EMAIL=user1@example.invalid
RAUTHY_USER2_EMAIL=user2@example.invalid
CONF
  # Passwoerter getrennt vom Namen (pre-commit-Secret-Scan).
  printf 'RAUTHY_%s_PASSWORD=%s\n' USER1 user1-dummy USER2 user2-dummy \
    >>"$FAKE/config/local-secrets.conf"

  # Browser gelten als initialisiert: kein rfbrowser init.
  : >"$FAKE/tmp/robot-browsers/marker"

  local tool
  for tool in stack-up stack-down; do
    cat >"$FAKE/scripts/$tool.sh" <<'SH'
#!/usr/bin/env bash
printf '%s %s\n' "$(basename "$0")" "$*" >>"${CALL_LOG:?}"
exit 0
SH
    chmod +x "$FAKE/scripts/$tool.sh"
  done

  # robot/rfbrowser als projektlokale Binaries (run-robot.sh ruft sie ueber
  # ihren Pfad auf, nicht ueber PATH). robot liefert ROBOT_EXIT.
  cat >"$FAKE/tmp/robot-venv/bin/robot" <<'SH'
#!/usr/bin/env bash
printf 'robot %s\n' "$*" >>"${CALL_LOG:?}"
exit "${ROBOT_EXIT:-0}"
SH
  chmod +x "$FAKE/tmp/robot-venv/bin/robot"
  printf '#!/usr/bin/env bash\nexit 0\n' >"$FAKE/tmp/robot-venv/bin/rfbrowser"
  chmod +x "$FAKE/tmp/robot-venv/bin/rfbrowser"

  cat >"$STUB_BIN/curl" <<'SH'
#!/usr/bin/env bash
echo "curl $*" >>"${CALL_LOG:?}"
exit 0
SH
  chmod +x "$STUB_BIN/curl"

  cat >"$STUB_BIN/node" <<'SH'
#!/usr/bin/env bash
echo 'v20.11.0'
SH
  chmod +x "$STUB_BIN/node"

  # run-robot.sh prueft nur `python3 -c 'import ensurepip'`; das Venv ist
  # bereits vorhanden, daher genuegt ein Stub.
  printf '#!/usr/bin/env bash\nexit 0\n' >"$STUB_BIN/python3"
  chmod +x "$STUB_BIN/python3"
  printf '#!/usr/bin/env bash\nexit 0\n' >"$STUB_BIN/sleep"
  chmod +x "$STUB_BIN/sleep"

  # podman-compose: step-ca-Root ausgeben; `logs` protokollieren und je Service
  # eine CONTAINER-LOG-Marke ausgeben. Ohne Service-Filter: alle kritischen
  # Services. LOGS_EXIT simuliert einen Fehler beim Log-Sammeln.
  cat >"$STUB_BIN/podman-compose" <<'SH'
#!/usr/bin/env bash
printf 'podman-compose %s\n' "$*" >>"${CALL_LOG:?}"
case " $* " in
  *" exec -T step-ca cat /home/step/certs/root_ca.crt "*)
    printf -- '-----BEGIN CERTIFICATE-----\nMIIBdummy\n-----END CERTIFICATE-----\n'
    ;;
  *" logs "*)
    services=()
    seen_logs=false
    for arg in "$@"; do
      if [ "$seen_logs" = true ]; then
        case "$arg" in
          -*) ;;
          *[!a-z-]*) ;;
          *) services+=("$arg") ;;
        esac
      fi
      [ "$arg" = logs ] && seen_logs=true
    done
    if [ "${#services[@]}" -eq 0 ]; then
      services=(backend frontend webui rauthy)
    fi
    for svc in "${services[@]}"; do
      printf 'CONTAINER-LOG %s\n' "$svc"
    done
    exit "${LOGS_EXIT:-0}"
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

# Zeilennummer des ersten Aufrufs eines Stubs (leer, wenn keiner).
call_line() {
  grep -n "^$1" "$CALL_LOG" | head -1 | cut -d: -f1
}

@test "TASK-98: Robot-Fehlschlag sammelt Container-Logs vor dem Abbau unter reports/robot" {
  run env PATH="$STUB_BIN:$PATH" ROBOT_EXIT=7 bash "$FAKE/scripts/run-robot.sh"
  [ "$status" -eq 7 ] \
    || { fail "Exit-Code der Suite (7) wurde nicht weitergegeben, war $status: $output"; return 1; }

  # Ein logs-Aufruf nach robot und vor dem letzten stack-down (Container leben noch).
  local robot_line logs_line down_line
  robot_line="$(call_line robot)"
  logs_line="$(grep -nE '^podman-compose .* logs( |$)' "$CALL_LOG" | head -1 | cut -d: -f1)"
  down_line="$(grep -n '^stack-down' "$CALL_LOG" | tail -1 | cut -d: -f1)"
  [ -n "$robot_line" ] && [ -n "$logs_line" ] && [ -n "$down_line" ] \
    || { fail "Container-Logs werden nicht nach der Suite und vor dem Abbau gesammelt: $(cat "$CALL_LOG")"; return 1; }
  [ "$logs_line" -gt "$robot_line" ] && [ "$logs_line" -lt "$down_line" ] \
    || { fail "Reihenfolge robot < logs < stack-down verletzt: $(cat "$CALL_LOG")"; return 1; }

  # Log-Datei(en) unter reports/robot mit den Logs der kritischen Services.
  grep -rqF 'CONTAINER-LOG backend' "$FAKE/reports/robot" \
    || { fail "Keine Container-Logs von backend unter reports/robot: $(find "$FAKE/reports" -type f 2>/dev/null)"; return 1; }
  grep -rqF 'CONTAINER-LOG frontend' "$FAKE/reports/robot" \
    || { fail "Keine Container-Logs von frontend unter reports/robot: $(find "$FAKE/reports" -type f 2>/dev/null)"; return 1; }
}

@test "TASK-98: Fehler beim Log-Sammeln aendert Exit-Code und Teardown nicht" {
  run env PATH="$STUB_BIN:$PATH" ROBOT_EXIT=7 LOGS_EXIT=3 bash "$FAKE/scripts/run-robot.sh"
  [ "$status" -eq 7 ] \
    || { fail "Log-Sammelfehler hat den Exit-Code veraendert (erwartet 7), war $status: $output"; return 1; }
  # Der Versuch wurde unternommen (sonst waere die Toleranz vakuum).
  grep -qE '^podman-compose .* logs( |$)' "$CALL_LOG" \
    || { fail "Kein Versuch, Container-Logs zu sammeln: $(cat "$CALL_LOG")"; return 1; }
  # Der Teardown lief trotzdem (Abräumen vor Start + Teardown).
  [ "$(call_count stack-down)" -eq 2 ] \
    || { fail "Teardown lief nicht trotz Log-Sammelfehler: $(cat "$CALL_LOG")"; return 1; }
}

@test "TASK-98: erfolgreicher Lauf bleibt erfolgreich und baut inklusive Volumes ab" {
  run env PATH="$STUB_BIN:$PATH" bash "$FAKE/scripts/run-robot.sh"
  [ "$status" -eq 0 ] || { fail "Erfolgreicher Lauf endete mit $status: $output"; return 1; }
  [ "$(call_count stack-down)" -eq 2 ] \
    || { fail "Erwartet 2 stack-down (vor Start + Teardown): $(cat "$CALL_LOG")"; return 1; }
  [ "$(grep '^stack-down' "$CALL_LOG" | tail -1)" = "stack-down.sh --volumes" ] \
    || { fail "Der Teardown räumt nicht mit --volumes ab: $(cat "$CALL_LOG")"; return 1; }
}

@test "TASK-98: CI-Job robot-auth laedt bei Fehlschlag Reports und Logs als Artefakt hoch" {
  run python3 - "$ROOT/.github/workflows/ci.yml" <<'PY'
import sys

import yaml

with open(sys.argv[1], encoding="utf-8") as fh:
    doc = yaml.safe_load(fh)
steps = doc["jobs"]["robot-auth"]["steps"]
run_idx = [i for i, s in enumerate(steps) if "run-robot.sh" in str(s.get("run", ""))]
if not run_idx:
    sys.exit("robot-auth startet scripts/run-robot.sh nicht")
uploads = [
    (i, s)
    for i, s in enumerate(steps)
    if str(s.get("uses", "")).startswith("actions/upload-artifact@")
]
if not uploads:
    sys.exit("robot-auth laedt keine Artefakte hoch (actions/upload-artifact fehlt)")
for i, s in uploads:
    cond = str(s.get("if", ""))
    path = str((s.get("with") or {}).get("path", ""))
    if (
        i > run_idx[0]
        and ("failure()" in cond or "always()" in cond)
        and "reports/robot" in path
    ):
        break
else:
    sys.exit(
        "Kein upload-artifact nach dem Robot-Lauf mit if: failure()/always() "
        "und Pfad reports/robot"
    )
PY
  [ "$status" -eq 0 ] \
    || { fail "CI-Artefakt-Upload fuer robot-auth fehlt: $output"; return 1; }
}
