//! `PhoneNumber`: E.164, typed with the usual separators.
//!
//! Pattern: Value object — `+`, country code and number, 7 to 15 digits in all. Spaces, hyphens,
//! dots, slashes and brackets may separate what is typed; the stored text (`as_str`) is the plain
//! `+<digits>`, `typed` the text as the person wrote it. No country is guessed for a number without
//! `+`: [`ContactValue::parse`] refuses it, and [`PhoneNumber::parse_in`] completes it only with the region
//! of a locale the CALLER hands in. The rules of the countries are the crate `phonenumber`
//! (libphonenumber), used only here. The stored form has the E.164 shape; `parse` does not check that the
//! number is assigned, and keeps a trunk zero typed after the country code (`+49 (0)30`).

use phonenumber::{Mode, country};

use super::{ContactValue, ValueProblem};
use crate::{DisplayText, Language};

/// What may separate the digits of a typed number.
const SEPARATORS: &str = " -./()";

/// A valid international phone number. Two are equal when their plain forms are, however they were
/// written.
#[derive(Clone, Debug)]
pub struct PhoneNumber {
    plain: String,
    typed: String,
}

impl PartialEq for PhoneNumber {
    fn eq(&self, other: &Self) -> bool {
        self.plain == other.plain
    }
}

impl Eq for PhoneNumber {}

impl std::hash::Hash for PhoneNumber {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.plain.hash(state);
    }
}

impl PhoneNumber {
    /// The text as it was typed, separators included.
    #[must_use]
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Like [`ContactValue::parse`], but a number without `+` is read as a local number of the region of
    /// `locale`. The default region comes from the caller (the person's profile or locale, e.g. `de-CH` or
    /// `und-CH`), never from this crate. A number with `+` does not use it.
    ///
    /// # Errors
    /// The first rule the text breaks; [`ValueProblem::NoCountryCode`] when a local number cannot be completed
    /// (the locale names no known country, or the number is not valid there).
    pub fn parse_in(typed: &str, locale: &Language) -> Result<Self, ValueProblem> {
        let typed = typed.trim();
        if typed.is_empty() || typed.starts_with('+') {
            return Self::parse(typed);
        }
        if typed
            .chars()
            .any(|c| !c.is_ascii_digit() && !SEPARATORS.contains(c))
        {
            return Err(ValueProblem::PhoneCharacter);
        }
        let region: country::Id = locale
            .region()
            .and_then(|r| r.parse().ok())
            .ok_or(ValueProblem::NoCountryCode)?;
        let number = phonenumber::parse(Some(region), typed)
            .ok()
            .filter(phonenumber::PhoneNumber::is_valid)
            .ok_or(ValueProblem::NoCountryCode)?;
        let mut value = Self::parse(&number.format().mode(Mode::E164).to_string())?;
        value.typed = typed.to_string();
        Ok(value)
    }

    /// The number grouped as its country writes it internationally (`+49 30 12345678`). The plain form when
    /// the country rules do not know the number, or would write OTHER digits than the stored ones.
    pub(crate) fn grouped(&self) -> DisplayText {
        let grouped = phonenumber::parse(None, &self.plain)
            .ok()
            .filter(|n| n.is_valid() && n.format().mode(Mode::E164).to_string() == self.plain)
            .map(|n| n.format().mode(Mode::International).to_string());
        DisplayText::new(grouped.unwrap_or_else(|| self.plain.clone()))
    }
}

impl ContactValue for PhoneNumber {
    fn parse(typed: &str) -> Result<Self, ValueProblem> {
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(ValueProblem::Empty);
        }
        let Some(rest) = typed.strip_prefix('+') else {
            return Err(ValueProblem::NoCountryCode);
        };
        let mut digits = String::new();
        for c in rest.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else if !SEPARATORS.contains(c) {
                return Err(ValueProblem::PhoneCharacter);
            }
        }
        if digits.is_empty() || digits.starts_with('0') {
            return Err(ValueProblem::NoCountryCode);
        }
        if !(7..=15).contains(&digits.len()) {
            return Err(ValueProblem::PhoneLength);
        }
        Ok(Self {
            plain: format!("+{digits}"),
            typed: typed.to_string(),
        })
    }

    fn as_str(&self) -> &str {
        &self.plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separators_go_and_the_plain_form_stays() {
        let p = PhoneNumber::parse(" +49 (30) 1234-5678 ").unwrap();
        assert_eq!(p.as_str(), "+493012345678");
        assert_eq!(p.typed(), "+49 (30) 1234-5678");
    }

    #[test]
    fn each_rule_has_its_own_problem() {
        let cases = [
            ("", ValueProblem::Empty),
            ("030 123456", ValueProblem::NoCountryCode),
            ("+49 30 12a456", ValueProblem::PhoneCharacter),
            ("+49 30", ValueProblem::PhoneLength),
            ("+1234567890123456", ValueProblem::PhoneLength),
            ("+0301234567", ValueProblem::NoCountryCode),
            ("+", ValueProblem::NoCountryCode),
        ];
        for (typed, problem) in cases {
            assert_eq!(PhoneNumber::check(typed), Err(problem), "{typed:?}");
        }
    }

    fn lang(tag: &str) -> Language {
        <Language as crate::BasicValue>::parse(tag).unwrap()
    }

    #[test]
    fn a_local_number_takes_the_region_of_the_caller() {
        let german = PhoneNumber::parse_in(" 030 12345678 ", &lang("de-DE")).unwrap();
        assert_eq!(german.as_str(), "+493012345678");
        assert_eq!(german.typed(), "030 12345678");
        let swiss = PhoneNumber::parse_in("044 668 18 00", &lang("und-CH")).unwrap();
        assert_eq!(swiss.as_str(), "+41446681800");
        // A number with `+` does not use the region.
        let plus = PhoneNumber::parse_in("+49 30 12345678", &lang("und-CH")).unwrap();
        assert_eq!(plus.as_str(), "+493012345678");
    }

    #[test]
    fn a_local_number_is_never_guessed() {
        let cases = [
            ("", "de-DE", ValueProblem::Empty),
            ("030 12345678", "de", ValueProblem::NoCountryCode),
            ("030 12345678", "es-419", ValueProblem::NoCountryCode),
            ("12", "de-DE", ValueProblem::NoCountryCode),
            ("030 12a45678", "de-DE", ValueProblem::PhoneCharacter),
        ];
        for (typed, tag, problem) in cases {
            assert_eq!(
                PhoneNumber::parse_in(typed, &lang(tag)),
                Err(problem),
                "{typed:?} {tag}"
            );
        }
    }

    #[test]
    fn the_grouped_form_never_changes_the_digits() {
        let known = PhoneNumber::parse("+493012345678").unwrap();
        assert_eq!(known.grouped().as_str(), "+49 30 12345678");
        // A trunk zero stays stored as typed, so it is shown plain.
        let trunk = PhoneNumber::parse("+49 (0)30 12345678").unwrap();
        assert_eq!(trunk.as_str(), "+4903012345678");
        assert_eq!(trunk.grouped().as_str(), "+4903012345678");
        // An unknown country code is shown plain.
        let unknown = PhoneNumber::parse("+9990000000").unwrap();
        assert_eq!(unknown.grouped().as_str(), "+9990000000");
    }

    #[test]
    fn one_number_written_two_ways_is_one_number() {
        let a = PhoneNumber::parse("+49 30 12345678").unwrap();
        let b = PhoneNumber::parse("+493012345678").unwrap();
        assert_eq!(a, b);
        let set: std::collections::HashSet<_> = [a, b].into_iter().collect();
        assert_eq!(set.len(), 1);
    }
}
