//! The permanent address of a record: `freesynergy://<site>/<module>?id=<AS2 id>`.
//!
//! Pattern: Value Object, parsed once at the edge (Adapter over `iri-string`). Decided form (files plan, 30.11.2026):
//! only this `?id` form is stored; the path form with names is for display and is not this type. The address is
//! untrusted input: it may show and navigate, never invoke a command.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

use crate::contract_name::ProviderName;
use crate::iri::URI_MAX;
use crate::{BasicValue, CheckedName, Reference, TypeProblem};

/// The scheme of a record address.
pub const RECORD_SCHEME: &str = "freesynergy";

/// The longest host name (RFC 1035).
const SITE_MAX: usize = 253;

/// The longest written address: an id of [`URI_MAX`] bytes, each percent-encoded, and the rest.
const ADDRESS_MAX: usize = 3 * URI_MAX + 512;

/// What is percent-encoded in `?id=`: everything but the unreserved characters (RFC 3986), `:` and `/`.
const ID_ENCODED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b':')
    .remove(b'/');

/// Pattern: Value Object - where the owning module runs: this device (`local`) or the host name of an instance. Never
/// a path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AddressSite(String);

impl AddressSite {
    /// This device.
    #[must_use]
    pub fn local() -> Self {
        Self("local".to_owned())
    }

    /// `local` or a host name, in the one canonical form: lower case, an international name as its A-label.
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: not a host name (no user, no port, no path).
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let host = idna::domain_to_ascii_strict(text).map_err(|_| TypeProblem::Character)?;
        if host.len() > SITE_MAX {
            return Err(TypeProblem::TooLong);
        }
        // a trailing or a doubled dot would be a second spelling of one site
        if host.split('.').any(str::is_empty) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(host))
    }

    /// The word or host, for the outer edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - site, owning module (its provider name, `AppStream` id) and the record's AS2 `id`. No name
/// and no path of the record. `Display` writes the canonical address.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String", into = "String"))]
pub struct RecordAddress {
    site: AddressSite,
    module: ProviderName,
    id: Reference,
}

impl RecordAddress {
    /// The address of the record `id` of `module` at `site`.
    #[must_use]
    pub fn new(site: AddressSite, module: ProviderName, id: Reference) -> Self {
        Self { site, module, id }
    }

    /// Read a written address.
    ///
    /// # Errors
    /// `UnsafeScheme`: another scheme; `BadUri`: another shape (user, port, fragment, further path or query);
    /// `Empty`, `TooLong` and the errors of the parts.
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > ADDRESS_MAX {
            return Err(TypeProblem::TooLong);
        }
        let (scheme, rest) = text.split_once(':').ok_or(TypeProblem::BadUri)?;
        if !scheme.eq_ignore_ascii_case(RECORD_SCHEME) {
            return Err(TypeProblem::UnsafeScheme);
        }
        let (site, rest) = rest
            .strip_prefix("//")
            .and_then(|r| r.split_once('/'))
            .ok_or(TypeProblem::BadUri)?;
        let (module, id) = rest.split_once("?id=").ok_or(TypeProblem::BadUri)?;
        if site.contains(['@', ':', '?', '#', '%']) || module.contains(['/', '?', '#']) {
            return Err(TypeProblem::BadUri);
        }
        Ok(Self {
            site: AddressSite::parse(site)?,
            module: ProviderName::parse(module)?,
            id: decoded_id(id)?,
        })
    }

    /// The same record, with `local` resolved to `site`: `local` never leaves the device. An address that already names
    /// a site stays as it is.
    #[must_use]
    pub fn on(mut self, site: &AddressSite) -> Self {
        if self.site == AddressSite::local() {
            self.site = site.clone();
        }
        self
    }

    /// Where the module runs.
    #[must_use]
    pub fn site(&self) -> &AddressSite {
        &self.site
    }

    /// The owning module.
    #[must_use]
    pub fn module(&self) -> &ProviderName {
        &self.module
    }

    /// The record's AS2 `id`.
    #[must_use]
    pub fn id(&self) -> &Reference {
        &self.id
    }
}

impl std::fmt::Display for RecordAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{RECORD_SCHEME}://{}/{}?id={}",
            self.site.as_str(),
            self.module,
            utf8_percent_encode(&self.id.canonical(), ID_ENCODED)
        )
    }
}

/// The id of `?id=`: only what [`ID_ENCODED`] leaves plain and whole percent codes may stand there.
fn decoded_id(written: &str) -> Result<Reference, TypeProblem> {
    let mut bytes = written.bytes();
    while let Some(b) = bytes.next() {
        let plain = b.is_ascii_alphanumeric() || b"-._~:/".contains(&b);
        let code = b == b'%'
            && bytes.next().is_some_and(|h| h.is_ascii_hexdigit())
            && bytes.next().is_some_and(|h| h.is_ascii_hexdigit());
        if !plain && !code {
            return Err(TypeProblem::BadUri);
        }
    }
    let text = percent_decode_str(written)
        .decode_utf8()
        .map_err(|_| TypeProblem::BadUri)?;
    let id = Reference::parse(&text)?;
    // `Reference` trims: an id with blanks around it would be another id (its case is normalised, so not compared)
    if text.trim() != text {
        return Err(TypeProblem::BadUri);
    }
    Ok(id)
}

impl TryFrom<String> for RecordAddress {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        Self::parse(&text).map_err(|problem| format!("{problem:?}"))
    }
}

impl From<RecordAddress> for String {
    fn from(address: RecordAddress) -> Self {
        address.to_string()
    }
}
