//! `Decimal`: an exact decimal number, a 64-bit whole number and a scale.
//!
//! Pattern: Adapter – our value object (`mantissa: i64`, `scale: u8`, so `1250` with scale 2 is `12.50`) over the free
//! crate `rust_decimal` (MIT, pure Rust, no `std` I/O, so it builds for `wasm32-unknown-unknown`). Deviation from a
//! plain adapter: the arithmetic is ours (`decimal_math.rs`), because `rust_decimal` rounds without telling when a
//! result needs more than its 96 bits; here a result is exact or an error. `rust_decimal` reads and writes the text
//! and is the bridge for programs that already use it ([`Decimal::to_rust_decimal`]).
//!
//! Text form (XML Schema `xsd:decimal`, so it fits AS2 and JSON-LD as a string, never as a JSON number that a reader
//! may turn into a float): optional sign, digits with an optional `.` and digits (`-12.50`, also `.5` and `5.`). No exponent, no spaces. The
//! scale as written is kept (`12.50` stays `12.50`, money); [`Decimal::normalized`] drops trailing zeros. Equality,
//! order and hash compare the number, not the scale: `1.0 == 1.00`.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::str::FromStr;

use crate::{MathProblem, TypeProblem};

/// An exact decimal number: `mantissa / 10^scale`.
#[derive(Clone, Copy, Debug)]
pub struct Decimal {
    pub(crate) mantissa: i64,
    pub(crate) scale: u8,
}

impl Decimal {
    /// The most decimal places a `Decimal` holds (an `i64` has 19 digits; the products of two numbers must fit `i128`).
    pub const MAX_SCALE: u8 = 18;
    /// Zero, scale 0.
    pub const ZERO: Self = Self {
        mantissa: 0,
        scale: 0,
    };

    /// `mantissa / 10^scale`.
    ///
    /// # Errors
    /// [`MathProblem::Scale`] when `scale` is more than [`Decimal::MAX_SCALE`].
    pub fn new(mantissa: i64, scale: u8) -> Result<Self, MathProblem> {
        if scale > Self::MAX_SCALE {
            return Err(MathProblem::Scale);
        }
        Ok(Self { mantissa, scale })
    }

    /// A whole number, scale 0.
    #[must_use]
    pub fn from_i64(n: i64) -> Self {
        Self {
            mantissa: n,
            scale: 0,
        }
    }

    /// The whole number in front of the scale (`1250` for `12.50`).
    #[must_use]
    pub fn mantissa(&self) -> i64 {
        self.mantissa
    }

    /// The number of decimal places (`2` for `12.50`).
    #[must_use]
    pub fn scale(&self) -> u8 {
        self.scale
    }

    /// Whether the number is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.mantissa == 0
    }

    /// Whether the number is below zero.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.mantissa < 0
    }

    /// The same number without trailing zeros in the fraction (`12.50` gives `12.5`, `3.00` gives `3`).
    #[must_use]
    pub fn normalized(&self) -> Self {
        let (mut m, mut s) = (self.mantissa, self.scale);
        while s > 0 && m % 10 == 0 {
            m /= 10;
            s -= 1;
        }
        Self {
            mantissa: m,
            scale: s,
        }
    }

    /// The same number as a `rust_decimal::Decimal`, for programs that use that crate. Never fails: 64 bit and
    /// scale 18 fit its 96 bit and scale 28.
    #[must_use]
    pub fn to_rust_decimal(&self) -> rust_decimal::Decimal {
        rust_decimal::Decimal::new(self.mantissa, u32::from(self.scale))
    }

    /// Read a number the way the text form says.
    ///
    /// # Errors
    /// [`TypeProblem::Empty`], [`TypeProblem::BadDecimal`] (not the text form), [`TypeProblem::OutOfRange`] (more than
    /// 64 bit or more than [`Decimal::MAX_SCALE`] places; digits are never cut off).
    pub fn parse(typed: &str) -> Result<Self, TypeProblem> {
        let t = typed.trim();
        if t.is_empty() {
            return Err(TypeProblem::Empty);
        }
        let body = t.strip_prefix(['-', '+']).unwrap_or(t);
        let (int, frac) = body.split_once('.').unwrap_or((body, ""));
        let digits = |s: &str| s.bytes().all(|c| c.is_ascii_digit());
        // xsd:decimal: `([0-9]+ (\. [0-9]*)?) | (\. [0-9]+)`, so `.5` and `5.` are numbers.
        if !(digits(int) && digits(frac)) || (int.is_empty() && frac.is_empty()) {
            return Err(TypeProblem::BadDecimal);
        }
        // `rust_decimal` wants digits on both sides of the point; the value is the same.
        let sign = if t.starts_with('-') { "-" } else { "" };
        let int = if int.is_empty() { "0" } else { int };
        let text = if frac.is_empty() {
            format!("{sign}{int}")
        } else {
            format!("{sign}{int}.{frac}")
        };
        let exact =
            rust_decimal::Decimal::from_str_exact(&text).map_err(|_| TypeProblem::OutOfRange)?;
        Self::try_from(exact).map_err(|_| TypeProblem::OutOfRange)
    }
}

impl TryFrom<rust_decimal::Decimal> for Decimal {
    type Error = MathProblem;

    /// Exact or an error: more than 64 bit is [`MathProblem::Overflow`], more places than allowed
    /// [`MathProblem::Scale`].
    fn try_from(d: rust_decimal::Decimal) -> Result<Self, MathProblem> {
        let scale = u8::try_from(d.scale()).map_err(|_| MathProblem::Scale)?;
        let mantissa = i64::try_from(d.mantissa()).map_err(|_| MathProblem::Overflow)?;
        Self::new(mantissa, scale)
    }
}

impl FromStr for Decimal {
    type Err = TypeProblem;

    fn from_str(s: &str) -> Result<Self, TypeProblem> {
        Self::parse(s)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.to_rust_decimal(), f)
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        // Both fit `i128` after scaling to the larger scale (9.3e18 * 1e18 < 1.7e38).
        let s = self.scale.max(other.scale);
        let a = i128::from(self.mantissa) * 10i128.pow(u32::from(s - self.scale));
        let b = i128::from(other.mantissa) * 10i128.pow(u32::from(s - other.scale));
        a.cmp(&b)
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl Hash for Decimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let n = self.normalized();
        n.mantissa.hash(state);
        n.scale.hash(state);
    }
}
