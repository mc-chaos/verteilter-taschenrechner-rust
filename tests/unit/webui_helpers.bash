# Linting: shellcheck tests/unit/webui_helpers.bash
# Testing: bats tests/unit
# Frameworks: bats, node
#
# Gemeinsame Helfer für die WebUI-Tests (TASK-18).
#
# Alle Helfer prüfen den bestätigten Ist-Zustand gegen den fachlichen Vertrag
# aus docs/SPECS.md §8. Ein fehlender Pfad oder eine fehlende Zeichenkette
# lässt den aufrufenden Test rot werden; negative Prüfungen laufen nie auf
# einem nicht existierenden Ziel (erst Existenz prüfen, dann Negation).

setup_webui_paths() {
  ROOT="$(cd "${BATS_TEST_FILENAME%/*}/../.." && pwd)"
  WEBUI="$ROOT/services/webui"
}

fail() {
  echo "FEHLGESCHLAGEN: $*" >&3
  return 1
}

required_file() {
  [ -f "$1" ] || fail "Datei fehlt: $1"
}

# Quelltext der Oberfläche (HTML, CSS, JavaScript) als ein Text.
webui_source_text() {
  required_file "$WEBUI/index.html" || return 1
  find "$WEBUI" -type f \( -name '*.html' -o -name '*.css' -o -name '*.js' \) -print0 \
    | sort -z | xargs -0 cat
}

assert_source_contains() {
  local needle="$1" hay
  hay="$(webui_source_text)" || return 1
  grep -qF -- "$needle" <<<"$hay" || fail "Im WebUI-Quelltext fehlt: $needle"
}

assert_source_matches() {
  local regex="$1" hay
  hay="$(webui_source_text)" || return 1
  grep -qE -- "$regex" <<<"$hay" || fail "Im WebUI-Quelltext fehlt Muster: $regex"
}

css_text() {
  local files
  files="$(find "$WEBUI" -type f -name '*.css' 2>/dev/null | sort)"
  [ -n "$files" ] || { fail "Keine CSS-Datei unter $WEBUI"; return 1; }
  find "$WEBUI" -type f -name '*.css' -print0 | sort -z | xargs -0 cat
}

js_text() {
  local files
  files="$(find "$WEBUI" -type f -name '*.js' 2>/dev/null | sort)"
  [ -n "$files" ] || { fail "Keine JavaScript-Datei unter $WEBUI"; return 1; }
  find "$WEBUI" -type f -name '*.js' -print0 | sort -z | xargs -0 cat
}

# Nginx: alle *.conf unter der WebUI. Kommentare werden vor jeder Prüfung
# entfernt, damit eine auskommentierte Direktive keinen Test grün macht.
nginx_conf_files() {
  local files
  files="$(find "$WEBUI" -type f -name '*.conf' 2>/dev/null | sort)"
  [ -n "$files" ] || { fail "Keine Nginx-Konfiguration (*.conf) unter $WEBUI"; return 1; }
  printf '%s\n' "$files"
}

nginx_active() {
  local files f
  files="$(nginx_conf_files)" || return 1
  while IFS= read -r f; do
    sed -e 's/#.*$//' "$f"
  done <<<"$files"
}

nginx_flat() {
  nginx_active | tr '\n' ' ' | tr -s '[:space:]' ' '
}

assert_nginx_contains() {
  local needle="$1" text
  text="$(nginx_active)" || return 1
  grep -qF -- "$needle" <<<"$text" || fail "In der Nginx-Konfiguration fehlt: $needle"
}

assert_nginx_matches() {
  local regex="$1" text
  text="$(nginx_flat)" || return 1
  grep -qE -- "$regex" <<<"$text" || fail "In der Nginx-Konfiguration fehlt Muster: $regex"
}

# location_block <awk-Muster> gibt den ersten passenden location-Block aus.
location_block() {
  local pattern="$1"
  nginx_active | awk -v pat="$pattern" '
    !inside && $0 ~ pat { inside = 1; opened = 0; depth = 0 }
    inside {
      print
      t = $0; o = gsub(/\{/, "{", t)
      t = $0; c = gsub(/\}/, "}", t)
      if (o > 0) opened = 1
      depth += o - c
      if (opened && depth <= 0) exit
    }
  '
}

assert_location_contains() {
  local pattern="$1" needle="$2" block
  block="$(location_block "$pattern")" || return 1
  [ -n "$block" ] || { fail "location fehlt: $pattern"; return 1; }
  grep -qF -- "$needle" <<<"$block" || {
    fail "In location $pattern fehlt: $needle"
    echo "--- Block ---" >&3
    printf '%s\n' "$block" >&3
    return 1
  }
}

assert_location_matches() {
  local pattern="$1" regex="$2" block
  block="$(location_block "$pattern")" || return 1
  [ -n "$block" ] || { fail "location fehlt: $pattern"; return 1; }
  grep -qE -- "$regex" <<<"$block" || {
    fail "In location $pattern fehlt Muster: $regex"
    echo "--- Block ---" >&3
    printf '%s\n' "$block" >&3
    return 1
  }
}
