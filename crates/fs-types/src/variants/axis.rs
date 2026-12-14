//! [`Axis`]: one thing a variant can differ on.
//!
//! Pattern: Strategy – each axis brings its own widening rule; the lookup in [`Chain`](super::Chain) is written once.

use super::{Chain, Surroundings, WhenMissing};
use crate::{BasicValue, Language};

/// Pattern: Strategy – one axis a variant can differ on, with its own widening rule.
pub trait Axis: Clone + Eq + Send + Sync + Sized + 'static {
    /// The next wider value (`de-AT` to `de`), `None` when there is none.
    #[must_use]
    fn wider(&self) -> Option<Self>;

    /// The value a chain holds when nothing is wanted at all.
    #[must_use]
    fn unsaid() -> Option<Self>;

    /// The viewer's chain on this axis.
    fn wanted(around: &Surroundings) -> &Chain<Self>;

    /// What a thing may do when the wanted value is missing. Default: another value may be shown, told as a fallback.
    /// An axis whose values are not stand-ins for each other (the medium) answers [`WhenMissing::ShowNothing`].
    #[must_use]
    fn when_missing() -> WhenMissing {
        WhenMissing::ShowAnother
    }
}

/// RFC 4647 section 3.4 (Lookup): the last subtag goes, and a single-letter subtag that is then last goes with it.
/// An empty chain holds `en` (ADR 0057).
impl Axis for Language {
    fn wider(&self) -> Option<Self> {
        let tag = self.canonical();
        let (mut head, _) = tag.rsplit_once('-')?;
        while let Some((shorter, last)) = head.rsplit_once('-') {
            if last.len() != 1 {
                break;
            }
            head = shorter;
        }
        Self::parse(head).ok()
    }

    fn unsaid() -> Option<Self> {
        Self::parse("en").ok()
    }

    fn wanted(around: &Surroundings) -> &Chain<Self> {
        around.languages()
    }
}
