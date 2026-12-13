//! OpenTelemetry helpers of the domain core `calc_core`.
//!
//! Parses and renders W3C `traceparent` values and derives span links from a
//! stored backend `traceparent`, as described in `docs/SPECS.md` sections 5, 7
//! and 11.

use std::fmt;

const VERSION_LEN: usize = 2;
const TRACE_ID_LEN: usize = 32;
const SPAN_ID_LEN: usize = 16;
const TRACE_FLAGS_LEN: usize = 2;

/// A validated W3C `traceparent` (`version-trace_id-span_id-flags`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceParent {
    version: String,
    trace_id: String,
    span_id: String,
    trace_flags: u8,
}

impl TraceParent {
    /// Parses a W3C `traceparent`.
    ///
    /// Returns `None` for malformed input: missing fields or wrong lengths,
    /// non-lowercase-hex characters, version `ff`, or an all-zero `trace_id`
    /// or `span_id`. For version `00` trailing fields are rejected; for future
    /// versions (`version > 00`) the first four fields are parsed and trailing
    /// fields are ignored, as W3C requires for forward compatibility.
    pub fn parse(input: &str) -> Option<Self> {
        let mut parts = input.split('-');
        let version = parts.next()?;
        let trace_id = parts.next()?;
        let span_id = parts.next()?;
        let flags = parts.next()?;

        if version.len() != VERSION_LEN
            || trace_id.len() != TRACE_ID_LEN
            || span_id.len() != SPAN_ID_LEN
            || flags.len() != TRACE_FLAGS_LEN
        {
            return None;
        }
        if !is_hex(version) || !is_hex(trace_id) || !is_hex(span_id) || !is_hex(flags) {
            return None;
        }
        if version == "ff" || is_all_zero(trace_id) || is_all_zero(span_id) {
            return None;
        }
        // Version 00 has an exact field count; future versions may add fields.
        if version == "00" && parts.next().is_some() {
            return None;
        }

        let trace_flags = u8::from_str_radix(flags, 16).ok()?;
        Some(Self {
            version: version.to_string(),
            trace_id: trace_id.to_string(),
            span_id: span_id.to_string(),
            trace_flags,
        })
    }

    /// W3C version field.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// 32 hex-character trace ID.
    pub fn trace_id(&self) -> &str {
        &self.trace_id
    }

    /// 16 hex-character span ID.
    pub fn span_id(&self) -> &str {
        &self.span_id
    }

    /// Trace flags as a number (bit 0 is the sampled flag).
    pub fn trace_flags(&self) -> u8 {
        self.trace_flags
    }
}

impl fmt::Display for TraceParent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}-{}-{}-{:02x}",
            self.version, self.trace_id, self.span_id, self.trace_flags
        )
    }
}

/// A span link that connects a consuming span to a stored trace context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanLink {
    trace_id: String,
    span_id: String,
}

impl SpanLink {
    /// Derives the link (trace ID and span ID, without flags) from a stored
    /// backend `traceparent`.
    pub fn from_traceparent(trace_parent: &TraceParent) -> Self {
        Self {
            trace_id: trace_parent.trace_id.clone(),
            span_id: trace_parent.span_id.clone(),
        }
    }

    /// 32 hex-character trace ID of the linked context.
    pub fn trace_id(&self) -> &str {
        &self.trace_id
    }

    /// 16 hex-character span ID of the linked context.
    pub fn span_id(&self) -> &str {
        &self.span_id
    }
}

/// Baut den SQLCommenter-Kommentar `/*traceparent='…'*/` für eine
/// PostgreSQL-Abfrage, damit `pg_otel` die Abfrage der Trace zuordnet.
pub fn sqlcommenter_comment(trace_parent: &TraceParent) -> String {
    format!("/*traceparent='{}'*/", trace_parent)
}

/// Checks for lowercase hexadecimal characters, as required by W3C.
fn is_hex(input: &str) -> bool {
    input
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Checks whether an ID consists only of `0` characters.
fn is_all_zero(input: &str) -> bool {
    input.bytes().all(|b| b == b'0')
}
