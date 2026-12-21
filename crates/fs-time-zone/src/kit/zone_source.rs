//! The conformance kit of `ZoneSource`: `run` is what every source (system, bundled, a later one) must pass.
//!
//! Pattern: Template method - one fixed list of rows; the first row a source breaks is returned. Builds for wasm
//! (no file system, no platform call): the system source on wasm is covered by `run_not_on_platform`.

use fs_kernel_types::{BasicValue, Date, LocalDateTime, TimeZoneName, Utc};

use crate::{SystemTzdb, ZoneProblem, ZoneSource};

/// A rule a source broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ZoneSourceRule {
    /// Z1: a source with a version gives a non-empty one.
    VersionNotEmpty,
    /// Z2: a name from the source's own list resolves to a zone of that name.
    ListedNameResolves,
    /// Z3: the picker list is not empty, sorted and has no name twice.
    PickerListSorted,
    /// Z4: `Europe/Berlin` has +1 h in winter and +2 h in summer.
    OffsetFollowsRules,
    /// Z5: wall clock to UTC and back is the identity for an ordinary time.
    RoundTrip,
    /// Z6: the hour that does not exist (clock jumps forward) is read with the offset before the gap.
    GapIsCompatible,
    /// Z7: the hour that exists twice (clock goes back) is read as the first occurrence.
    FoldIsFirst,
    /// Z8: the zone `Utc` has offset 0 and changes nothing.
    UtcIsIdentity,
    /// Z9: the system source answers "not on this platform" on wasm and never otherwise.
    SystemAnswersByPlatform,
}

/// The reference zone of the rows (a zone with DST in every tz database).
const REFERENCE: &str = "Europe/Berlin";

fn local(date: &str, h: u8, m: u8) -> Option<LocalDateTime> {
    LocalDateTime::new(Date::parse(date).ok()?, h, m, 0).ok()
}

/// Run every row on `source`.
///
/// # Errors
/// The first rule the source breaks.
pub fn run(source: &dyn ZoneSource) -> Result<(), ZoneSourceRule> {
    use ZoneSourceRule as R;
    if source.version().is_some_and(|v| v.as_str().is_empty()) {
        return Err(R::VersionNotEmpty);
    }
    let listed = source.zone_names();
    if listed.items.is_empty() || listed.items.windows(2).any(|w| w[0] >= w[1]) {
        return Err(R::PickerListSorted);
    }
    if let Some(first) = listed.items.first() {
        let ok = source
            .zone(first)
            .is_ok_and(|z| z.iana_name() == Some(first));
        if !ok {
            return Err(R::ListedNameResolves);
        }
    }
    let berlin = TimeZoneName::parse(REFERENCE).map_err(|_| R::ListedNameResolves)?;
    let zone = source.zone(&berlin).map_err(|_| R::ListedNameResolves)?;
    let at = |date: &str, h: u8, m: u8| local(date, h, m).ok_or(R::RoundTrip);
    let offset = |d: &str| -> Result<i32, ZoneSourceRule> {
        let utc = zone
            .to_utc(&at(d, 12, 0)?)
            .map_err(|_| R::OffsetFollowsRules)?;
        zone.offset_at(&utc)
            .map(|o| o.seconds())
            .map_err(|_| R::OffsetFollowsRules)
    };
    if offset("2026-01-15")? != 3600 || offset("2026-07-15")? != 7200 {
        return Err(R::OffsetFollowsRules);
    }
    let noon = at("2026-07-15", 12, 0)?;
    let back = zone.to_utc(&noon).and_then(|u| zone.to_local(&u));
    if back != Ok(noon) {
        return Err(R::RoundTrip);
    }
    // 2026-03-29 02:30 does not exist in Berlin: the offset before the gap (+1 h) gives 01:30 UTC.
    let gap = zone.to_utc(&at("2026-03-29", 2, 30)?);
    if gap != Ok(Utc::from_millis(1_774_747_800_000)) {
        return Err(R::GapIsCompatible);
    }
    // 2026-10-25 02:30 exists twice: the first one is still summer time (+2 h), 00:30 UTC.
    let fold = zone.to_utc(&at("2026-10-25", 2, 30)?);
    if fold != Ok(Utc::from_millis(1_792_888_200_000)) {
        return Err(R::FoldIsFirst);
    }
    let utc_zone = crate::Zone::Utc;
    let same = utc_zone.to_utc(&noon).and_then(|u| utc_zone.to_local(&u));
    if same != Ok(noon)
        || utc_zone
            .offset_at(&Utc::from_millis(0))
            .map(|o| o.seconds())
            != Ok(0)
    {
        return Err(R::UtcIsIdentity);
    }
    Ok(())
}

/// The row of the system source: on wasm it must answer `NotOnThisPlatform`, elsewhere never.
///
/// # Errors
/// `SystemAnswersByPlatform` when it answers the wrong way round.
pub fn run_not_on_platform() -> Result<(), ZoneSourceRule> {
    let answer = SystemTzdb::detect();
    let wasm = cfg!(target_family = "wasm");
    let ok = match answer {
        Err(ZoneProblem::NotOnThisPlatform) => wasm,
        Err(_) | Ok(_) => !wasm,
    };
    if ok {
        Ok(())
    } else {
        Err(ZoneSourceRule::SystemAnswersByPlatform)
    }
}
