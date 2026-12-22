//! Link schemes: which ones a use may accept, and the floor no list may weaken.
//!
//! Pattern: Specification + Value object – [`SchemePolicy`] is one pure yes/no rule over a validated [`SchemeName`]; the
//! lists are data (`data/scheme-policies.toml`, compiled in, parsed once), the floor [`NEVER_ALLOWED`] is code.
//!
//! The scheme is cut from the RAW text by the RFC 3986 grammar (`ALPHA *( ALPHA / DIGIT / "+" / "-" / "." ) ":"`). Nothing
//! is trimmed or repaired: a leading space, a control character, a tab or line break inside (browsers strip those, so
//! `java\tscript:` would run) or a percent-encoded name is `Bad`, under every policy, `any_valid` included.

use std::collections::HashMap;
use std::sync::OnceLock;

/// The schemes no list and no profile may ever allow: they run code or read local data when opened (`javascript`,
/// `vbscript`; `data`, `blob`: content that bypasses the address; `file`: local files). Compared without regard to case.
pub const NEVER_ALLOWED: [&str; 5] = ["javascript", "vbscript", "data", "file", "blob"];

/// Why a scheme is not accepted.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SchemeProblem {
    /// Not a scheme by RFC 3986 (empty, a space, a control character, a percent code, no colon in an address).
    Bad,
    /// A well-formed scheme the policy does not allow, or one of the floor.
    NotAllowed(SchemeName),
}

/// A scheme name: valid by RFC 3986, stored in lower case.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SchemeName(Box<str>);

impl SchemeName {
    /// A name exactly as written (no trimming; any case is lowered).
    ///
    /// # Errors
    /// [`SchemeProblem::Bad`] when it is not `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`.
    pub fn parse(raw: &str) -> Result<Self, SchemeProblem> {
        let mut chars = raw.chars();
        let ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
        if ok {
            Ok(Self(raw.to_ascii_lowercase().into()))
        } else {
            Err(SchemeProblem::Bad)
        }
    }

    /// The scheme of an address, cut from the raw text before the first `:`.
    ///
    /// # Errors
    /// [`SchemeProblem::Bad`] when there is no colon or what stands before it is no scheme.
    pub fn of_address(address: &str) -> Result<Self, SchemeProblem> {
        address
            .split_once(':')
            .map_or(Err(SchemeProblem::Bad), |(head, _)| Self::parse(head))
    }

    /// The name in lower case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Is it on the floor [`NEVER_ALLOWED`]?
    #[must_use]
    pub fn is_floor(&self) -> bool {
        NEVER_ALLOWED.contains(&self.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Allowed {
    Listed(Vec<SchemeName>),
    AnyValid,
}

/// Which schemes a use may accept. A value: built once, validated, never changed in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemePolicy(Allowed);

impl SchemePolicy {
    /// Exactly these names (any case, stored lower case, doubles dropped). A floor name may be listed; it is still refused.
    ///
    /// # Errors
    /// [`SchemeProblem::Bad`] for the first name that is no scheme.
    pub fn listed<I, S>(names: I) -> Result<Self, SchemeProblem>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut out: Vec<SchemeName> = Vec::new();
        for n in names {
            let n = SchemeName::parse(n.as_ref())?;
            if !out.contains(&n) {
                out.push(n);
            }
        }
        Ok(Self(Allowed::Listed(out)))
    }

    /// Every valid name that is not on the floor: for readers of data a writer already checked. Never a default; for a
    /// field a person can click it is too wide (OS protocol handlers pass), see the cut.
    #[must_use]
    pub fn any_valid() -> Self {
        Self(Allowed::AnyValid)
    }

    /// The shipped list called `set` (`link`, `layout`); `None` when the data has no such list.
    #[must_use]
    pub fn shipped(set: &str) -> Option<Self> {
        shipped_sets().get(set).cloned()
    }

    /// The default of a link field (`link` in the data).
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped set exists.
    #[must_use]
    pub fn link() -> Self {
        Self::shipped("link").expect("data/scheme-policies.toml has [link]")
    }

    /// The default of a field binding in a layout (`layout` in the data).
    ///
    /// # Panics
    /// Never in a built crate: a test holds that the shipped set exists.
    #[must_use]
    pub fn layout() -> Self {
        Self::shipped("layout").expect("data/scheme-policies.toml has [layout]")
    }

    /// May a use of this policy have this scheme? The floor is always no.
    #[must_use]
    pub fn allows(&self, name: &SchemeName) -> bool {
        if name.is_floor() {
            return false;
        }
        match &self.0 {
            Allowed::Listed(l) => l.contains(name),
            Allowed::AnyValid => true,
        }
    }

    /// The whole check of an address: its scheme (raw, no repair) must be well formed and allowed.
    ///
    /// # Errors
    /// [`SchemeProblem::Bad`] or [`SchemeProblem::NotAllowed`] with the scheme.
    pub fn check_address(&self, address: &str) -> Result<SchemeName, SchemeProblem> {
        let name = SchemeName::of_address(address)?;
        if self.allows(&name) {
            Ok(name)
        } else {
            Err(SchemeProblem::NotAllowed(name))
        }
    }
}

const SHIPPED: &str = include_str!("../data/scheme-policies.toml");

fn shipped_sets() -> &'static HashMap<String, SchemePolicy> {
    static SETS: OnceLock<HashMap<String, SchemePolicy>> = OnceLock::new();
    SETS.get_or_init(|| read(SHIPPED))
}

/// Every table with a `schemes` array; a set with a bad name is left out (the test of the shipped file holds that none is).
fn read(data: &str) -> HashMap<String, SchemePolicy> {
    let table: toml::Table = data.parse().unwrap_or_default();
    table
        .iter()
        .filter_map(|(set, body)| {
            let names = body.get("schemes")?.as_array()?;
            let policy = SchemePolicy::listed(names.iter().filter_map(toml::Value::as_str)).ok()?;
            Some((set.clone(), policy))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_holds_both_sets_and_none_is_lost() {
        let table: toml::Table = SHIPPED.parse().unwrap();
        assert_eq!(shipped_sets().len(), table.len());
        assert!(SchemePolicy::link().allows(&SchemeName::parse("mailto").unwrap()));
        assert!(SchemePolicy::layout().allows(&SchemeName::parse("ssh").unwrap()));
    }

    #[test]
    fn the_older_lists_cannot_drift_from_the_floor() {
        for s in crate::iri::UNSAFE_FOR_LINK
            .iter()
            .chain(&crate::iri::UNSAFE_FOR_IMAGE)
        {
            assert!(
                NEVER_ALLOWED.contains(s),
                "{s} is blocked by Link but not on the floor"
            );
        }
    }
}
