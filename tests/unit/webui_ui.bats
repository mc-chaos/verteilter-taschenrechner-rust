#!/usr/bin/env bats
# Linting: shellcheck tests/unit/webui_ui.bats
# Testing: bats tests/unit/webui_ui.bats
# Frameworks: bats, node
#
# TASK-18, Abnahmekriterien 1-4 und der HTML-Teil von 9: statische Oberfläche.
# Vertrag: docs/SPECS.md §8 (Layout, Zustände/Texte, Validierung, Barriere-
# freiheit, HTML-Cache und Trace-Metaelement).

setup() {
  load webui_helpers
  setup_webui_paths
}

@test "AC1: HTML zeigt Eingabe und Ergebnis oben sowie Verlauf unten" {
  required_file "$WEBUI/index.html" || return 1
  assert_source_contains "Neue Berechnung" || return 1
  assert_source_contains "Aktuelles Ergebnis" || return 1
  assert_source_contains "Letzte 10 Berechnungen" || return 1
  assert_source_contains "Berechnen" || return 1
  assert_source_matches 'aria-label=["'"'"']Rechenart["'"'"']' || return 1

  local ops=('+' '−' '×' '÷') op
  for op in "${ops[@]}"; do
    assert_source_contains "$op" || return 1
  done

  grep -qE '<ol[ >]' "$WEBUI/index.html" \
    || fail "Verlauf ist keine nummerierte Liste (<ol>)" || return 1

  local form_line history_line
  form_line="$(grep -nF "Neue Berechnung" "$WEBUI/index.html" | head -1 | cut -d: -f1)"
  history_line="$(grep -nF "Letzte 10 Berechnungen" "$WEBUI/index.html" | head -1 | cut -d: -f1)"
  [ -n "$form_line" ] && [ -n "$history_line" ] && [ "$form_line" -lt "$history_line" ] \
    || fail "Der Verlauf muss im Dokument unter dem Eingabebereich liegen" || return 1
}

@test "AC1: CSS teilt horizontal und stapelt unter 820px" {
  local css
  css="$(css_text)" || return 1
  grep -q '@media' <<<"$css" \
    || fail "Keine Media-Query im CSS" || return 1
  grep -q '820px' <<<"$css" \
    || fail "Kein Umbruchpunkt 820px im CSS" || return 1
  grep -qE '(grid-template-columns|display[[:space:]]*:[[:space:]]*flex)' <<<"$css" \
    || fail "Kein horizontales Split-Layout (Grid/Flex) im CSS" || return 1
}

@test "AC2: alle spezifizierten Zustands- und Fehlertexte sind vorhanden" {
  local texts=(
    "Bereit"
    "Berechnung läuft …"
    "Berechnungen werden geladen …"
    "Noch keine Berechnungen vorhanden."
    "Berechnungen sind momentan nicht verfügbar."
    "Die letzten Berechnungen konnten nicht geladen werden."
    "Ungültige Antwort beim Laden der Berechnungen."
    "Zeitpunkt unbekannt"
    "Die Berechnung konnte nicht ausgeführt werden."
    "Die Berechnung hat kein gültiges Ergebnis geliefert."
    "Der Rechendienst ist momentan nicht erreichbar."
    "Null ist als Divisor nicht erlaubt."
    "—"
  )
  local text
  for text in "${texts[@]}"; do
    assert_source_contains "$text" || return 1
  done
}

@test "AC3: Validierung normalisiert Komma und sperrt Division durch Null" {
  local module
  module="$(find "$WEBUI" -type f -name 'validation.js' 2>/dev/null | sort | head -1)"
  [ -n "$module" ] || fail "Kein validation.js unter $WEBUI" || return 1

  node - "$module" <<'NODE'
const v = require(process.argv[2]);
let failed = false;
function check(name, cond) {
  if (!cond) { console.error("FEHLGESCHLAGEN: " + name); failed = true; }
}
function eq(name, actual, expected) {
  check(name + " (erwartet " + JSON.stringify(expected) + ", erhalten " + JSON.stringify(actual) + ")", actual === expected);
}

eq("Komma wird zu Punkt", v.normalizeDecimal(" 1,5 "), "1.5");
eq("Punkt bleibt Punkt", v.normalizeDecimal("2.25"), "2.25");

const ok = v.validateOperands("1,5", "2", "+");
check("gültige Eingabe ist erlaubt", ok.ok === true);
eq("erster Wert wird normalisiert", ok.first, "1.5");
eq("zweiter Wert wird normalisiert", v.validateOperands("1", "2,5", "+").second, "2.5");

const div0 = v.validateOperands("1", "0", "/");
check("Division durch 0 ist gesperrt", div0.ok === false);
eq("Meldung bei Divisor 0", div0.error, "Null ist als Divisor nicht erlaubt.");
check("Division durch -0 ist gesperrt", v.validateOperands("1", "-0", "/").ok === false);
check("Division durch -0.0 ist gesperrt", v.validateOperands("1", "-0.0", "/").ok === false);
check("0 als Summand ist erlaubt", v.validateOperands("1", "0", "+").ok === true);

check("führender Dezimalpunkt ist erlaubt", v.validateOperands(".5", "1", "+").ok === true);
check("Buchstaben sind ungültig", v.validateOperands("abc", "1", "+").ok === false);
check("elf Nachkommastellen sind ungültig", v.validateOperands("0.12345678901", "1", "+").ok === false);
check("zehn Nachkommastellen sind gültig", v.validateOperands("0.1234567890", "1", "+").ok === true);
check("+1 Billion ist gültig", v.validateOperands("1000000000000", "1", "+").ok === true);
check("über +1 Billion ist ungültig", v.validateOperands("1000000000001", "1", "+").ok === false);
check("-1 Billion ist gültig", v.validateOperands("-1000000000000", "1", "+").ok === true);
check("unter -1 Billion ist ungültig", v.validateOperands("-1000000000001", "1", "+").ok === false);

process.exit(failed ? 1 : 0);
NODE
}

@test "AC4: Labels, aria-invalid, role=alert, aria-live und Fokusdarstellung" {
  required_file "$WEBUI/index.html" || return 1

  node - "$WEBUI/index.html" <<'NODE'
const fs = require("fs");
const html = fs.readFileSync(process.argv[2], "utf8");
const controls = [...html.matchAll(/<(input|select|textarea)\b[^>]*>/gi)].map((m) => m[0]);
const ids = controls.map((t) => (t.match(/\bid=["']([^"']+)["']/) || [])[1]).filter(Boolean);
const labelFor = new Set([...html.matchAll(/<label\b[^>]*\bfor=["']([^"']+)["']/gi)].map((m) => m[1]));
const ohneLabel = ids.filter((id) => !labelFor.has(id));
if (controls.length < 3) {
  console.error("FEHLGESCHLAGEN: weniger als drei Formular-Controls gefunden");
  process.exit(1);
}
if (ohneLabel.length) {
  console.error("FEHLGESCHLAGEN: Controls ohne sichtbares Label: " + ohneLabel.join(", "));
  process.exit(1);
}
NODE
  [ $? -eq 0 ] || return 1

  assert_source_matches 'role=["'"'"']alert["'"'"']' || return 1
  assert_source_matches 'aria-live=["'"'"']assertive["'"'"']' || return 1
  assert_source_matches 'aria-atomic=["'"'"']true["'"'"']' || return 1
  assert_source_matches 'aria-live=["'"'"']polite["'"'"']' || return 1
  assert_source_contains 'aria-invalid' || return 1

  local ol_tag
  ol_tag="$(grep -oiE '<ol[^>]*>' "$WEBUI/index.html" | head -1)"
  [ -n "$ol_tag" ] || fail "Keine Verlaufsliste (<ol>) gefunden" || return 1
  grep -qE 'aria-(label|labelledby)=' <<<"$ol_tag" \
    || fail "Verlaufsliste hat keinen zugänglichen Namen" || return 1
  grep -q 'aria-busy' <<<"$ol_tag" \
    || fail "Verlaufsliste hat kein aria-busy" || return 1

  local css
  css="$(css_text)" || return 1
  grep -qE ':focus' <<<"$css" \
    || fail "Keine Fokusdarstellung im CSS" || return 1
  grep -q 'prefers-reduced-motion' <<<"$css" \
    || fail "Keine prefers-reduced-motion-Regel im CSS" || return 1
}

@test "AC9: HTML enthält das leere Trace-Metaelement" {
  required_file "$WEBUI/index.html" || return 1
  local meta
  meta="$(grep -oiE '<meta[^>]*otel-traceparent[^>]*>' "$WEBUI/index.html" | head -1)"
  [ -n "$meta" ] || fail "Kein otel-traceparent-Metaelement im HTML" || return 1
  grep -qE 'content=["'"'"']{2}' <<<"$meta" \
    || fail "Das Trace-Metaelement muss leer sein (content=\"\"): $meta" || return 1
}

@test "Auth: 401 leitet auf /auth/login um und jeder API-Aufruf prueft das" {
  local js fetches guards
  js="$(js_text)" || return 1

  grep -qE 'LOGIN_PATH[[:space:]]*=[[:space:]]*"/auth/login"' <<<"$js" \
    || fail "Kein LOGIN_PATH /auth/login im JS" || return 1
  grep -qE 'status[[:space:]]*===[[:space:]]*401' <<<"$js" \
    || fail "Keine 401-Erkennung im JS" || return 1
  grep -qF 'window.location.assign(LOGIN_PATH)' <<<"$js" \
    || fail "401 leitet nicht auf /auth/login um" || return 1

  # Jeder tracedFetch-Aufruf behandelt die 401-Antwort.
  fetches="$(grep -c 'await tracedFetch(' <<<"$js")"
  guards="$(grep -cE 'if[[:space:]]*\(isUnauthorized\(response\)\)' <<<"$js")"
  [ "$fetches" -ge 1 ] || { fail "Keine tracedFetch-Aufrufe gefunden"; return 1; }
  [ "$guards" -eq "$fetches" ] \
    || fail "Nur $guards von $fetches API-Aufrufen behandeln 401" || return 1
}

@test "Sicherheit: WebUI speichert keine Tokens in localStorage/sessionStorage" {
  local js
  js="$(js_text)" || return 1
  ! grep -qE '(localStorage|sessionStorage)' <<<"$js" \
    || fail "WebUI-JS nutzt localStorage/sessionStorage" || return 1
}

@test "API-Aufrufe senden credentials: same-origin ohne Token-Credentials" {
  local js fetches creds
  js="$(js_text)" || return 1

  fetches="$(grep -c 'await tracedFetch(' <<<"$js")"
  creds="$(grep -c 'credentials: "same-origin"' <<<"$js")"
  [ "$fetches" -ge 1 ] || { fail "Keine tracedFetch-Aufrufe gefunden"; return 1; }
  [ "$creds" -eq "$fetches" ] \
    || fail "Nur $creds von $fetches Aufrufen nutzen credentials: same-origin" || return 1

  ! grep -qE 'credentials:[[:space:]]*"(include|omit)"' <<<"$js" \
    || fail "Abweichende credentials-Option gefunden" || return 1
}

@test "Verlauf: Anzeige ist rollenabhaengig (Nutzer 10, Admin bis 30)" {
  local js
  js="$(js_text)" || return 1

  grep -qE 'USER_HISTORY_LIMIT[[:space:]]*=[[:space:]]*10' <<<"$js" \
    || fail "Kein Nutzer-Limit 10" || return 1
  grep -qE 'ADMIN_HISTORY_LIMIT[[:space:]]*=[[:space:]]*30' <<<"$js" \
    || fail "Kein Admin-Limit 30" || return 1
  grep -qE 'rows\.length[[:space:]]*>[[:space:]]*USER_HISTORY_LIMIT' <<<"$js" \
    || fail "Anzeige unterscheidet nicht nach gelieferter Rollenmenge" || return 1
  grep -qF 'Admin-Ansicht' <<<"$js" \
    || fail "Keine Admin-Ansicht im Verlaufstitel" || return 1

  # Kein clientseitiges Kappen auf 10: die API begrenzt rollenabhaengig.
  ! grep -qE 'slice\(0,[[:space:]]*10\)' <<<"$js" \
    || fail "Verlauf wird clientseitig auf 10 gekappt" || return 1
}

@test "Einzelabruf: 404 zeigt eine einheitliche Meldung ohne Existenz-Offenbarung" {
  local js
  js="$(js_text)" || return 1

  grep -qF 'RESULT_NOT_FOUND_MESSAGE = "Der Eintrag wurde nicht gefunden."' <<<"$js" \
    || fail "Keine einheitliche 404-Meldung" || return 1
  grep -qE 'response\.status[[:space:]]*===[[:space:]]*404' <<<"$js" \
    || fail "Keine 404-Behandlung im Einzelabruf" || return 1
  grep -A2 -F 'response.status === 404' <<<"$js" \
    | grep -qF 'showRecordDetail(RESULT_NOT_FOUND_MESSAGE)' \
    || fail "404-Zweig nutzt nicht die einheitliche Meldung" || return 1

  # Kein eigener 403-Zweig, der fremde Existenz verraten koennte.
  ! grep -qE 'status[[:space:]]*===[[:space:]]*403' <<<"$js" \
    || fail "403 wird getrennt von 404 behandelt" || return 1

  # Die Meldung interpoliert weder ID noch Status.
  grep -qF 'const RESULT_NOT_FOUND_MESSAGE' <<<"$js" \
    && ! grep -qE 'RESULT_NOT_FOUND_MESSAGE[[:space:]]*=.*\$\{' <<<"$js" \
    || fail "404-Meldung interpoliert Laufzeitwerte" || return 1

  required_file "$WEBUI/index.html" || return 1
  grep -qF 'id="record-detail"' "$WEBUI/index.html" \
    || fail "Kein Detailbereich fuer die Meldung im HTML" || return 1
}

# TASK-90: Der Kopf der WebUI nennt immer das Projekt (Rust).
# Geprueft wird nur der sichtbare Text des <header>-Blocks, nicht die
# gesamte Datei: Tags werden entfernt, Whitespace eingeebnet, damit der
# Name auch bei Aufteilung auf Tags oder Zeilen gefunden wird.

# Sichtbarer Text des ersten <header>-Blocks einer HTML-Datei.
webui_header_text() {
  local file="$1"
  required_file "$file" || return 1
  sed -n '/<header[ >]/,/<\/header>/p' "$file" \
    | tr '\n' ' ' \
    | sed -e 's/<[^>]*>//g' \
    | tr -s '[:space:]' ' '
}

# Erfolg nur, wenn der Kopf einen nichtleeren Text hat und darin das
# Wort Rust als eigenstaendiges Wort vorkommt.
header_shows_project_name() {
  local text
  text="$(webui_header_text "$1")" || return 1
  [ -n "${text// /}" ] || return 1
  grep -qwF -- 'Rust' <<<"$text"
}

@test "TASK-90: Kopf der WebUI zeigt den Projektnamen Rust" {
  required_file "$WEBUI/index.html" || return 1
  if ! header_shows_project_name "$WEBUI/index.html"; then
    fail "Projektname Rust fehlt im Kopf (header) der WebUI. Kopftext: $(webui_header_text "$WEBUI/index.html")"
    return 1
  fi
}

@test "TASK-90: Kopf-Pruefung scheitert ohne Rust und besteht mit Rust" {
  local ohne mit
  ohne="$(mktemp "${BATS_TEST_TMPDIR:-/tmp/opencode}/kopf-ohne-rust.XXXXXX.html")"
  mit="$(mktemp "${BATS_TEST_TMPDIR:-/tmp/opencode}/kopf-mit-rust.XXXXXX.html")"
  printf '%s\n' \
    '<header class="masthead">' \
    '  <p class="eyebrow">Dezimalpräzision · verteilt</p>' \
    '  <h1>Verteilter <span>Taschenrechner</span></h1>' \
    '</header>' > "$ohne"
  printf '%s\n' \
    '<header class="masthead">' \
    '  <p class="eyebrow">Dezimalpräzision · verteilt · <span>Rust</span></p>' \
    '  <h1>Verteilter <span>Taschenrechner</span></h1>' \
    '</header>' > "$mit"

  run header_shows_project_name "$ohne"
  local ohne_status="$status"
  run header_shows_project_name "$mit"
  local mit_status="$status"
  rm -f "$ohne" "$mit"

  [ "$ohne_status" -ne 0 ] \
    || fail "Kopf-Pruefung muss ohne Rust fehlschlagen" || return 1
  [ "$mit_status" -eq 0 ] \
    || fail "Kopf-Pruefung muss Rust im Kopf erkennen (auch in Tags aufgeteilt)" || return 1
}
