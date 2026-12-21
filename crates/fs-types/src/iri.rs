//! Link and Reference: absolute URIs and IRIs.
//!
//! Pattern: Adapter over the free crate `iri-string` (RFC 3986 URI, RFC 3987 IRI, syntax-based normalisation). A
//! `Link` is normalised (scheme and host in lower case, dot segments removed) because two spellings of one link
//! should be one value; a `Reference` is an identity (AS2 `id`) and gets only the case and percent-code normalisation of RFC 3986 6.2.2.1 and
//! 6.2.2.2 (never the path, never dot segments), so two spellings of one id compare equal.

use crate::types_capnp::BasicType;
use iri_string::types::IriStr;
use std::fmt::Write as _;

use crate::{BasicValue, TypeProblem};

/// Longest URI we accept, in bytes (the usual practical limit of servers).
pub const URI_MAX: usize = 2048;

/// Check that `typed` is an absolute IRI and return it trimmed.
pub(crate) fn absolute(typed: &str) -> Result<&str, TypeProblem> {
    let t = typed.trim();
    if t.is_empty() {
        return Err(TypeProblem::Empty);
    }
    if t.len() > URI_MAX {
        return Err(TypeProblem::TooLong);
    }
    if IriStr::new(t).is_ok() {
        return Ok(t);
    }
    // Distinguish "no scheme" from "broken": a relative reference is a well-formed but not absolute.
    if iri_string::types::IriReferenceStr::new(t).is_ok() {
        Err(TypeProblem::NotAbsolute)
    } else {
        Err(TypeProblem::BadUri)
    }
}

/// Check `typed` as an absolute IRI that does not use one of the `blocked` schemes (case-insensitive); the IRI.
pub(crate) fn checked<'a>(typed: &'a str, blocked: &[&str]) -> Result<&'a IriStr, TypeProblem> {
    let iri = IriStr::new(absolute(typed)?).map_err(|_| TypeProblem::BadUri)?;
    if blocked
        .iter()
        .any(|b| iri.scheme_str().eq_ignore_ascii_case(b))
    {
        return Err(TypeProblem::UnsafeScheme);
    }
    Ok(iri)
}

/// The normal form of a link (see [`Link`]).
pub(crate) fn normalized(iri: &IriStr) -> String {
    if iri.authority_str().is_some() {
        return iri.normalize().to_string();
    }
    let rest = &iri.as_str()[iri.scheme_str().len()..];
    format!("{}{rest}", iri.scheme_str().to_ascii_lowercase())
}

/// The schemes a link may not have: a frontend may make a link clickable, and these run code or embed a document
/// (provisional rule, DESIGN.md). The one list for [`Link`] and [`crate::ContactAddress`]: both go through
/// `checked_for_link`, there is no second copy.
pub(crate) const UNSAFE_FOR_LINK: [&str; 3] = ["javascript", "vbscript", "data"];

/// Check `typed` as an absolute IRI whose scheme is not in the list of unsafe link schemes (`UnsafeScheme` otherwise).
pub(crate) fn checked_for_link(typed: &str) -> Result<&IriStr, TypeProblem> {
    checked(typed, &UNSAFE_FOR_LINK)
}
/// The same for a picture: a small `data:` image is legitimate.
pub(crate) const UNSAFE_FOR_IMAGE: [&str; 2] = ["javascript", "vbscript"];

/// A link: an absolute URI or IRI. With a host (`//`) it is normalised (scheme and host in lower case, dot segments
/// removed, percent codes of unreserved characters decoded and hex digits in upper case); without one (`mailto:`,
/// `urn:`, `tel:`) only the scheme is put in lower case, because dot segments there are part of the name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Link(String);

impl BasicValue for Link {
    const KIND: BasicType = BasicType::Link;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        checked_for_link(typed).map(|iri| Self(normalized(iri)))
    }

    fn canonical(&self) -> String {
        self.0.clone()
    }

    /// An `https://` start for typed text that has no scheme and looks like a host name (`example.org/x`).
    fn suggest(typed: &str, _known: &[&str]) -> Vec<String> {
        let t = typed.trim();
        let host = t.split('/').next().unwrap_or("");
        if t.is_empty()
            || t.contains(':')
            || host.contains('@')
            || !host.contains('.')
            || host.starts_with('.')
        {
            return Vec::new();
        }
        let candidate = format!("https://{t}");
        if Self::check(&candidate).is_ok() {
            vec![candidate]
        } else {
            Vec::new()
        }
    }
}

/// The syntax-based normal form of a reference (RFC 3986 6.2.2.1 case, 6.2.2.2 percent codes): scheme and host in
/// lower case; for `urn:` the namespace id in lower case, and for `urn:uuid:` the UUID in lower case; percent codes
/// with upper-case hex, and the codes of unreserved ASCII (`A-Za-z0-9-._~`) decoded. The path, query, fragment and
/// user info keep their case; dot segments stay (no scheme-based normalisation).
fn reference_form(t: &str) -> String {
    let (scheme, rest) = t.split_once(':').unwrap_or((t, ""));
    let scheme = scheme.to_ascii_lowercase();
    let rest = percent_normal(rest);
    let rest = if scheme == "urn" {
        let (nid, nss) = rest.split_once(':').unwrap_or((rest.as_str(), ""));
        let nid = nid.to_ascii_lowercase();
        if nid == "uuid" {
            format!("{nid}:{}", nss.to_ascii_lowercase())
        } else if nss.is_empty() && !rest.contains(':') {
            nid
        } else {
            format!("{nid}:{nss}")
        }
    } else if let Some(after) = rest.strip_prefix("//") {
        let end = after.find(['/', '?', '#']).unwrap_or(after.len());
        let (authority, tail) = after.split_at(end);
        let (user, host) = authority
            .rsplit_once('@')
            .map_or(("", authority), |(u, h)| (u, h));
        let at = if authority.contains('@') { "@" } else { "" };
        format!("//{user}{at}{}{tail}", host.to_ascii_lowercase())
    } else {
        rest
    };
    format!("{scheme}:{rest}")
}

/// Percent codes with upper-case hex; a code of an unreserved ASCII character is replaced by the character.
fn percent_normal(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        let code = (b[i] == b'%' && i + 2 < b.len())
            .then(|| {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
                u8::from_str_radix(hex, 16).ok()
            })
            .flatten();
        if let Some(v) = code {
            if v.is_ascii_alphanumeric() || matches!(v, b'-' | b'.' | b'_' | b'~') {
                out.push(char::from(v));
            } else {
                let _ = write!(out, "%{v:02X}");
            }
            i += 3;
        } else {
            let ch = text[i..].chars().next().unwrap_or('%');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Check `typed` as the text of a reference (an absolute IRI with something after the scheme); it is returned trimmed
/// and as written (the one check of [`Reference`] and of the contact address, which keeps its spelling).
pub(crate) fn reference_text(typed: &str) -> Result<&str, TypeProblem> {
    let t = absolute(typed)?;
    // `x:` names nothing: a reference needs something after the scheme (the stand-ins refused it too).
    if t.split_once(':').is_none_or(|(_, rest)| rest.is_empty()) {
        return Err(TypeProblem::BadUri);
    }
    Ok(t)
}

/// A reference to an object: the absolute IRI that is its AS2 `id`, in the normal form of `reference_form`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Reference(String);

impl BasicValue for Reference {
    const KIND: BasicType = BasicType::Reference;

    fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = reference_text(typed)?;
        Ok(Self(reference_form(t)))
    }

    fn canonical(&self) -> String {
        self.0.clone()
    }

    /// Known ids that contain what is typed, shortest first.
    fn suggest(typed: &str, known: &[&str]) -> Vec<String> {
        let t = typed.trim();
        if t.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<String> = known
            .iter()
            .filter(|k| k.contains(t) && **k != t)
            .map(|k| (*k).to_owned())
            .collect();
        out.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
        out
    }
}
