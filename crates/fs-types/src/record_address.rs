//! The permanent address of a record: `freesynergy://<site>/<module>?id=<AS2 id>`.
//!
//! Pattern: Value Object, parsed once at the edge (Adapter over `iri-string`). Decided form (files plan, 30.11.2026):
//! only this `?id` form is stored; the path form with names is for display and is not this type. The address is
//! untrusted input: it may show and navigate, never invoke a command.

use crate::contract_name::ProviderName;
use crate::{Reference, TypeProblem};

/// The scheme of a record address.
pub const RECORD_SCHEME: &str = "freesynergy";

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

    /// `local` or a host name, in lower case.
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: not a host name (no user, no port, no path).
    pub fn parse(_text: &str) -> Result<Self, TypeProblem> {
        todo!("MT-1a")
    }

    /// The word or host, for the outer edge.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value Object - site, owning module (its provider name, AppStream id) and the record's AS2 `id`. No name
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
    pub fn parse(_text: &str) -> Result<Self, TypeProblem> {
        todo!("MT-1a")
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
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("MT-1a")
    }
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
