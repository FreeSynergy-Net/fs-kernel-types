//! `UnitRef`: the unit of a `Measure`: a currency, a unit of measure, or a unit of our own.
//!
//! Pattern: Value object (a sum type, valid on construction). Money is not a type of its own: it is a unit
//! (ISO 4217), as in Valueflows `om2:Unit`; hours, pieces and kilograms are units the same way.
//!
//! Text form, one string for AS2 and JSON-LD: `iso4217:EUR` (ISO 4217 alphabetic code, three capital letters),
//! `rec20:KGM` (UN/ECE Recommendation 20 common code, one to three capital letters or digits), `ucum:kg` (a UCUM code,
//! see [`UcumCode`]; the lists `iso4217:` and `rec20:` stay as they are), or an absolute IRI for
//! a unit of our own (`https://example.org/units/service-hour`). The text is checked for its form only; whether the
//! code exists is the catalogue's to say (no copy of the ISO list is kept here).

use crate::{BasicValue, Reference, TypeProblem, UcumCode};

/// An ISO 4217 alphabetic currency code; only [`UnitRef::currency`] builds one, so it is always a code of the shipped list
/// (`data/iso4217.toml`, versioned data; `XXX`, "no currency involved", is one of them).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CurrencyCode(String);

impl CurrencyCode {
    /// The code (`EUR`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A UN/ECE Recommendation 20 common code; only [`UnitRef::ece`] builds one, so it is always one to three capital
/// letters or digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct EceCode(String);

impl EceCode {
    /// The code (`KGM`).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Which list a unit comes from. More lists may follow (`non_exhaustive`); every value is checked on construction.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnitRef {
    /// A currency, ISO 4217 alphabetic code (`EUR`).
    Currency(CurrencyCode),
    /// A unit of measure, UN/ECE Recommendation 20 common code (`KGM`, `HUR`, `C62`).
    Ece(EceCode),
    /// A unit of measure, UCUM code (`kg`, `[lb_av]`, `Cel`).
    Ucum(UcumCode),
    /// A unit named by an absolute IRI.
    Own(Reference),
}

const CURRENCY: &str = "iso4217:";

/// The ISO 4217 list as shipped data (a new edition is a new version of the file).
const ISO_4217: &str = include_str!("../data/iso4217.toml");

fn currency_codes() -> &'static std::collections::HashSet<String> {
    static CODES: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    CODES.get_or_init(|| {
        let table: toml::Table = ISO_4217.parse().unwrap_or_default();
        table
            .get("codes")
            .and_then(toml::Value::as_array)
            .map(|codes| {
                codes
                    .iter()
                    .filter_map(|c| c.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    })
}
const ECE: &str = "rec20:";
const UCUM: &str = "ucum:";

impl UnitRef {
    /// A currency from its ISO 4217 alphabetic code.
    ///
    /// # Errors
    /// [`TypeProblem::BadUnit`] unless it is a code of the shipped ISO 4217 list (`data/iso4217.toml`): three capital
    /// letters is the form, the list says whether the code exists (`ZZZ` does not).
    pub fn currency(code: &str) -> Result<Self, TypeProblem> {
        let ok = currency_codes().contains(code);
        ok.then(|| Self::Currency(CurrencyCode(code.to_owned())))
            .ok_or(TypeProblem::BadUnit)
    }

    /// A unit of measure from its UN/ECE Recommendation 20 common code.
    ///
    /// # Errors
    /// [`TypeProblem::BadUnit`] unless it is one to three capital ASCII letters or digits.
    pub fn ece(code: &str) -> Result<Self, TypeProblem> {
        let ok = (1..=3).contains(&code.len())
            && code
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
        ok.then(|| Self::Ece(EceCode(code.to_owned())))
            .ok_or(TypeProblem::BadUnit)
    }

    /// A unit of measure from its UCUM code (form only; the unit table says whether the unit exists).
    ///
    /// # Errors
    /// The problem of [`UcumCode::parse`].
    pub fn ucum(code: &str) -> Result<Self, TypeProblem> {
        UcumCode::parse(code).map(Self::Ucum)
    }

    /// Whether both units carry the same annotations (`{piece}` against `{carton}` are different things). Only two UCUM
    /// units can differ in it; any other pair agrees.
    #[must_use]
    pub fn same_annotations(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Ucum(a), Self::Ucum(b)) => a.same_annotations(b),
            _ => true,
        }
    }

    /// Whether this is a currency (money is a unit of this kind).
    #[must_use]
    pub fn is_currency(&self) -> bool {
        matches!(self, Self::Currency(_))
    }

    /// Read the text form.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`], [`TypeProblem::BadUnit`] (a known prefix with a wrong code; for `ucum:` also the problems of [`UcumCode::parse`]), or the problem of
    /// [`Reference`] for a unit of our own.
    pub fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if let Some(code) = t.strip_prefix(CURRENCY) {
            return Self::currency(code);
        }
        if let Some(code) = t.strip_prefix(ECE) {
            return Self::ece(code);
        }
        if let Some(code) = t.strip_prefix(UCUM) {
            return Self::ucum(code);
        }
        Reference::parse(t).map(Self::Own)
    }

    /// The text form (equal units have equal text).
    #[must_use]
    pub fn canonical(&self) -> String {
        match self {
            Self::Currency(c) => format!("{CURRENCY}{}", c.as_str()),
            Self::Ece(c) => format!("{ECE}{}", c.as_str()),
            Self::Ucum(c) => format!("{UCUM}{}", c.as_str()),
            Self::Own(r) => r.canonical(),
        }
    }
}

impl std::fmt::Display for UnitRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.canonical())
    }
}
