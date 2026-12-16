//! `shows`: every value says how it is shown to a reader (cut component-and-value-kinds, A2 and A5).
//!
//! Pattern: Strategy – [`Shows`] is the one interface of "show me to this reader"; every value kind is its own
//! object behind it. The locale-aware words, patterns and separators (CLDR) are NOT here: they sit behind the
//! [`Formats`] port (Strategy), whose standard kind is one adapter crate over ICU4X. Without an adapter,
//! [`NeutralFormats`] answers the canonical (ISO) text, so nothing breaks. The shared check of an implementor is
//! `fs_kernel_types::kit::shows` (feature `conformance`).
//!
//! The answer is [`Presentation`] (reached as `fs_kernel_types::shows::Presentation`;
//! the root `Shown` stays the answer of a `Variants`). Which languages ship and the first call shapes of the adapter are DATA, see
//! `data/shows.toml` and `SHOWS.md` of this crate.

mod for_date;
mod for_date_time;
mod for_duration;
mod for_email;
mod for_local_date_time;
mod for_phone;
mod for_time;
mod formats;
mod length;
mod neutral;
mod parts;
mod plural;
mod presentation;
mod shipped;
mod show_how;
mod shows_trait;

pub use formats::Formats;
pub use length::ShowLength;
pub use neutral::NeutralFormats;
pub use parts::{DecimalSeparator, DisplayText, MachineForm, Reading, SortKey};
pub use plural::PluralCategory;
pub use presentation::Presentation;
pub use shipped::shipped_languages;
pub use show_how::ShowHow;
pub use shows_trait::Shows;
