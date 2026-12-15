//! Session-Verwaltung des BFF (`calc_frontend::session`).
//!
//! Das Session-Cookie traegt nur eine zufaellige Session-ID mit
//! HMAC-SHA256-Signatur. Das Access-Token liegt ausschliesslich im Speicher
//! des Frontends und wird nie in ein Cookie oder in den `localStorage`
//! geschrieben (docs/SPECS.md §15, FR-01).
//!
//! Die Kryptobausteine (SHA-256, HMAC, Base64url) sind bewusst lokal
//! implementiert: Die Crate hat keine Krypto-Abhaengigkeit, und ein neues
//! Crate waere eine Manifest-Aenderung, die diese Lane nicht verantwortet.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::{header, HeaderMap, HeaderValue};
use uuid::Uuid;

/// Name des Session-Cookies.
pub const SESSION_COOKIE: &str = "calc_session";
/// Name des kurzlebigen Cookies, das den `state` eines offenen Login-Vorgangs
/// an den initiierenden Browser bindet (RFC 9700, Login-CSRF).
pub const LOGIN_STATE_COOKIE: &str = "calc_login_state";
/// Gueltigkeitsdauer eines offenen Login-Vorgangs (state/PKCE) in Sekunden.
pub const PENDING_LOGIN_TTL_SECS: u64 = 600;

/// Liefert die aktuelle Unix-Zeit in Sekunden.
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

// -------------------------------------------------------------------------
// Base64url (RFC 4648 §5) ohne Padding
// -------------------------------------------------------------------------

const BASE64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Kodiert Bytes als Base64url ohne Padding.
pub fn base64url_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map(u32::from);
        let b2 = chunk.get(2).copied().map(u32::from);
        let triple = (b0 << 16) | (b1.unwrap_or(0) << 8) | b2.unwrap_or(0);
        out.push(BASE64URL[(triple >> 18) as usize & 0x3f] as char);
        out.push(BASE64URL[(triple >> 12) as usize & 0x3f] as char);
        if b1.is_some() {
            out.push(BASE64URL[(triple >> 6) as usize & 0x3f] as char);
        }
        if b2.is_some() {
            out.push(BASE64URL[triple as usize & 0x3f] as char);
        }
    }
    out
}

/// Dekodiert Base64url mit oder ohne Padding.
pub fn base64url_decode(text: &str) -> Result<Vec<u8>, String> {
    let text = text.trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for symbol in text.bytes() {
        let value = match symbol {
            b'A'..=b'Z' => symbol - b'A',
            b'a'..=b'z' => symbol - b'a' + 26,
            b'0'..=b'9' => symbol - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => {
                return Err(format!(
                    "Ungueltiges Base64url-Zeichen: {:?}",
                    symbol as char
                ))
            }
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    if bits >= 6 {
        return Err("Base64url endet mit einem unvollstaendigen Zeichen.".to_string());
    }
    Ok(out)
}

// -------------------------------------------------------------------------
// SHA-256 und HMAC-SHA256 (FIPS 180-4, RFC 2104)
// -------------------------------------------------------------------------

const SHA256_INIT: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Berechnet SHA-256 ueber `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut state = SHA256_INIT;
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in message.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }

    let mut out = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Berechnet HMAC-SHA256 mit dem Schluessel `key` ueber `data`.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut key_block = [0u8; BLOCK];
    if key.len() > BLOCK {
        key_block[..32].copy_from_slice(&sha256(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(BLOCK + data.len());
    inner.extend(key_block.iter().map(|byte| byte ^ 0x36));
    inner.extend_from_slice(data);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(BLOCK + 32);
    outer.extend(key_block.iter().map(|byte| byte ^ 0x5c));
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

// -------------------------------------------------------------------------
// PKCE und Zufall
// -------------------------------------------------------------------------

/// Erzeugt ein zufaelliges Token (64 Hex-Zeichen aus zwei UUIDv4).
pub fn random_token() -> String {
    let first = Uuid::new_v4().simple().to_string();
    let second = Uuid::new_v4().simple().to_string();
    format!("{first}{second}")
}

/// Erzeugt einen PKCE-`code_verifier` (43 bis 128 Zeichen, RFC 7636).
pub fn code_verifier() -> String {
    random_token()
}

/// Berechnet die PKCE-`code_challenge` (`S256`) zu einem Verifier.
pub fn code_challenge(verifier: &str) -> String {
    base64url_encode(&sha256(verifier.as_bytes()))
}

// -------------------------------------------------------------------------
// Cookie-Signatur
// -------------------------------------------------------------------------

/// Signiert eine Session-ID: `<id>.<hmac-base64url>`.
pub fn sign_session(secret: &[u8], session_id: &str) -> String {
    let mac = hmac_sha256(secret, session_id.as_bytes());
    format!("{session_id}.{}", base64url_encode(&mac))
}

/// Prueft die Cookie-Signatur und liefert die Session-ID.
///
/// Der Vergleich laeuft ueber die volle Laenge (konstante Zeit).
pub fn verify_session(secret: &[u8], value: &str) -> Option<String> {
    let (session_id, mac) = value.rsplit_once('.')?;
    if session_id.is_empty() {
        return None;
    }
    let given = base64url_decode(mac).ok()?;
    let expected = hmac_sha256(secret, session_id.as_bytes());
    if given.len() != expected.len() {
        return None;
    }
    let mut diff = 0u8;
    for (a, b) in given.iter().zip(expected.iter()) {
        diff |= a ^ b;
    }
    if diff == 0 {
        Some(session_id.to_string())
    } else {
        None
    }
}

/// Liest ein Cookie mit exakt diesem Namen aus den Request-Headern.
fn cookie_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let part = part.trim();
        if let Some(value) = part
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
        {
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

/// Liest das Session-Cookie aus den Request-Headern.
pub fn session_cookie(headers: &HeaderMap) -> Option<&str> {
    cookie_value(headers, SESSION_COOKIE)
}

/// Liest das Login-state-Cookie aus den Request-Headern.
pub fn login_state_cookie(headers: &HeaderMap) -> Option<&str> {
    cookie_value(headers, LOGIN_STATE_COOKIE)
}

/// Baut einen `Set-Cookie`-Header mit den gemeinsamen Attributen
/// (`Path=/`, `HttpOnly`, `SameSite=Lax`, `Max-Age`; `Secure` bei Bedarf).
fn set_cookie(name: &str, value: &str, max_age_secs: u64, secure: bool) -> HeaderValue {
    let mut cookie =
        format!("{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age_secs}");
    if secure {
        cookie.push_str("; Secure");
    }
    HeaderValue::from_str(&cookie).expect("Cookie ist ein gueltiger Header")
}

/// Baut den `Set-Cookie`-Header fuer eine Session.
pub fn session_set_cookie(value: &str, max_age_secs: u64, secure: bool) -> HeaderValue {
    set_cookie(SESSION_COOKIE, value, max_age_secs, secure)
}

/// Baut den `Set-Cookie`-Header zum Loeschen der Session.
pub fn session_clear_cookie(secure: bool) -> HeaderValue {
    session_set_cookie("", 0, secure)
}

/// Baut den `Set-Cookie`-Header fuer das Login-state-Cookie.
pub fn login_state_set_cookie(value: &str, max_age_secs: u64, secure: bool) -> HeaderValue {
    set_cookie(LOGIN_STATE_COOKIE, value, max_age_secs, secure)
}

/// Baut den `Set-Cookie`-Header zum Loeschen des Login-state-Cookies.
pub fn login_state_clear_cookie(secure: bool) -> HeaderValue {
    login_state_set_cookie("", 0, secure)
}

// -------------------------------------------------------------------------
// Session-Speicher (nur im Speicher, nie im Cookie)
// -------------------------------------------------------------------------

/// Serverseitige Session. Das Access-Token lebt nur hier im Speicher.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    /// Autoritativer Subjekt-Claim.
    pub sub: String,
    /// Anzeigename, nur fuer die Darstellung.
    pub name: String,
    /// Rollen aus dem Token.
    pub roles: Vec<String>,
    /// Access-Token; niemals im Cookie.
    pub access_token: String,
    /// Refresh-Token; ebenfalls nur im Speicher.
    pub refresh_token: Option<String>,
    /// ID-Token fuer das RP-initiierte Logout (`id_token_hint`).
    pub id_token: Option<String>,
    /// Ablaufzeit des Access-Tokens als Unix-Zeit.
    pub expires_at: u64,
}

impl Session {
    /// `true`, wenn die Rolle `admin` im Token steht.
    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|role| role == "admin")
    }
}

impl fmt::Debug for Session {
    /// Redigiert alle Token; nur Metadaten und Feld-Präsenz werden gezeigt.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("sub", &self.sub)
            .field("name", &self.name)
            .field("roles", &self.roles)
            .field("access_token", &"<gesetzt>")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<gesetzt>"),
            )
            .field("id_token", &self.id_token.as_ref().map(|_| "<gesetzt>"))
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// In-Memory-Ablage der Sessions, geteilt ueber `Arc`.
#[derive(Clone, Default)]
pub struct SessionStore {
    inner: Arc<Mutex<HashMap<String, Session>>>,
}

impl SessionStore {
    /// Erzeugt einen leeren Speicher.
    pub fn new() -> Self {
        Self::default()
    }

    /// Legt eine Session an und liefert ihre zufaellige ID.
    pub fn insert(&self, session: Session) -> String {
        let id = Uuid::new_v4().simple().to_string();
        self.lock().insert(id.clone(), session);
        id
    }

    /// Liest eine Session.
    pub fn get(&self, id: &str) -> Option<Session> {
        self.lock().get(id).cloned()
    }

    /// Ersetzt eine Session (zum Beispiel nach stillem Refresh).
    pub fn update(&self, id: &str, session: Session) {
        self.lock().insert(id.to_string(), session);
    }

    /// Entfernt eine Session und liefert sie zurueck.
    pub fn remove(&self, id: &str) -> Option<Session> {
        self.lock().remove(id)
    }

    /// Anzahl der aktiven Sessions.
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// `true`, wenn keine Session aktiv ist.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Session>> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Ein offener Login-Vorgang: PKCE-Verifier und Nonce zu einem `state`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLogin {
    /// PKCE-Verifier fuer den Code-Tausch.
    pub code_verifier: String,
    /// Nonce zur Pruefung des ID-Tokens.
    pub nonce: String,
    /// Anlagezeit als Unix-Zeit.
    pub created_at: u64,
}

/// In-Memory-Ablage offener Login-Vorgaenge.
#[derive(Clone, Default)]
pub struct PendingLogins {
    inner: Arc<Mutex<HashMap<String, PendingLogin>>>,
}

impl PendingLogins {
    /// Erzeugt eine leere Ablage.
    pub fn new() -> Self {
        Self::default()
    }

    /// Legt einen Vorgang ab und verwirft abgelaufene Eintraege.
    pub fn insert(&self, state: String, pending: PendingLogin, now: u64) {
        let mut guard = self.lock();
        guard.retain(|_, entry| now.saturating_sub(entry.created_at) <= PENDING_LOGIN_TTL_SECS);
        guard.insert(state, pending);
    }

    /// Nimmt einen Vorgang zu einem `state` heraus (einmalig verwendbar).
    pub fn take(&self, state: &str) -> Option<PendingLogin> {
        self.lock().remove(state)
    }

    /// Anzahl der offenen Vorgaenge.
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// `true`, wenn kein Vorgang offen ist.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, PendingLogin>> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn sha256_matches_known_vectors() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hmac_sha256_matches_rfc4231_case_two() {
        assert_eq!(
            hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn base64url_roundtrips_without_padding() {
        for data in [b"".as_slice(), b"f", b"fo", b"foo", b"foobar"] {
            let encoded = base64url_encode(data);
            assert!(!encoded.contains('='));
            assert_eq!(base64url_decode(&encoded).unwrap(), data);
        }
        assert_eq!(base64url_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn pkce_challenge_matches_rfc7636_example() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            code_challenge(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn session_cookie_signature_is_verified_and_tampering_rejected() {
        let secret = b"geheim";
        let signed = sign_session(secret, "session-1");
        assert_eq!(
            verify_session(secret, &signed).as_deref(),
            Some("session-1")
        );
        assert_eq!(verify_session(b"anders", &signed), None);
        assert_eq!(verify_session(secret, "session-1.ungueltig"), None);
        assert_eq!(verify_session(secret, "session-2.mac"), None);
    }

    #[test]
    fn session_cookie_is_read_from_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("a=1; calc_session=abc.def"),
        );
        assert_eq!(session_cookie(&headers), Some("abc.def"));
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("calc_session_extra=nein"),
        );
        assert_eq!(session_cookie(&headers), None);
    }

    #[test]
    fn pending_login_is_single_use_and_pruned() {
        let pending = PendingLogins::new();
        pending.insert(
            "state".to_string(),
            PendingLogin {
                code_verifier: "v".to_string(),
                nonce: "n".to_string(),
                created_at: 100,
            },
            100,
        );
        pending.insert(
            "alt".to_string(),
            PendingLogin {
                code_verifier: "v".to_string(),
                nonce: "n".to_string(),
                created_at: 0,
            },
            100 + PENDING_LOGIN_TTL_SECS + 1,
        );
        assert_eq!(pending.len(), 1);
        assert!(pending.take("state").is_none());
        assert!(pending.take("alt").is_some());
        assert!(pending.take("alt").is_none());
    }

    #[test]
    fn session_debug_redacts_tokens() {
        let session = Session {
            sub: "user-1".to_string(),
            name: "User Eins".to_string(),
            roles: vec!["user".to_string()],
            access_token: "access-geheim".to_string(),
            refresh_token: Some("refresh-geheim".to_string()),
            id_token: Some("id-geheim".to_string()),
            expires_at: 1,
        };
        let text = format!("{session:?}");
        for secret in ["access-geheim", "refresh-geheim", "id-geheim"] {
            assert!(
                !text.contains(secret),
                "Debug-Ausgabe darf Tokens nicht im Klartext zeigen"
            );
        }
        assert!(text.contains("<gesetzt>"));
    }

    #[test]
    fn session_store_keeps_tokens_in_memory() {
        let store = SessionStore::new();
        let id = store.insert(Session {
            sub: "user-1".to_string(),
            name: "User Eins".to_string(),
            roles: vec!["user".to_string()],
            access_token: "token".to_string(),
            refresh_token: None,
            id_token: None,
            expires_at: 1,
        });
        assert_eq!(store.get(&id).unwrap().access_token, "token");
        assert!(store.remove(&id).is_some());
        assert!(store.is_empty());
    }
}
