//! Both sources run the kit; mutants prove the rows are red when a source is wrong.

use fs_kernel_types::{BasicValue, TimeZoneName};
use fs_kernel_types_time_zone::kit::zone_source::{ZoneSourceRule, run, run_not_on_platform};
use fs_kernel_types_time_zone::{
    BundledTzdb, SourceKind, SystemTzdb, TzVersion, Zone, ZoneSource, preferred,
};
use jiff::tz::TimeZone;

#[test]
fn bundled_passes_the_kit() {
    assert_eq!(run(&BundledTzdb::new()), Ok(()));
    assert_eq!(BundledTzdb::new().kind(), SourceKind::Bundled);
}

#[test]
fn system_passes_the_kit_or_is_not_there() {
    match SystemTzdb::detect() {
        Ok(s) => {
            assert_eq!(s.kind(), SourceKind::System);
            assert_eq!(run(&s), Ok(()));
        }
        Err(e) => assert!(matches!(
            e.code(),
            "zone.no-database" | "zone.not-on-this-platform"
        )),
    }
}

#[test]
fn system_answers_by_platform() {
    assert_eq!(run_not_on_platform(), Ok(()));
}

#[test]
fn preferred_passes_the_kit() {
    assert_eq!(run(preferred().as_ref()), Ok(()));
}

#[test]
fn picker_list_has_the_names() {
    let page = BundledTzdb::new().zone_names();
    let berlin = TimeZoneName::parse("Europe/Berlin").unwrap();
    assert!(page.items.contains(&berlin));
    assert!(page.next.is_none());
}

/// Every lookup answers UTC: the offset rows must catch it.
struct AlwaysUtc(BundledTzdb);
impl ZoneSource for AlwaysUtc {
    fn kind(&self) -> SourceKind {
        SourceKind::Bundled
    }
    fn version(&self) -> Option<TzVersion> {
        self.0.version()
    }
    fn lookup(&self, _: &TimeZoneName) -> Option<TimeZone> {
        Some(TimeZone::UTC)
    }
    fn names(&self) -> Vec<TimeZoneName> {
        self.0.names()
    }
}

/// An empty picker list.
struct NoNames(BundledTzdb);
impl ZoneSource for NoNames {
    fn kind(&self) -> SourceKind {
        SourceKind::Bundled
    }
    fn version(&self) -> Option<TzVersion> {
        None
    }
    fn lookup(&self, n: &TimeZoneName) -> Option<TimeZone> {
        self.0.lookup(n)
    }
    fn names(&self) -> Vec<TimeZoneName> {
        Vec::new()
    }
}

#[test]
fn mutants_are_red() {
    assert_eq!(
        run(&AlwaysUtc(BundledTzdb::new())),
        Err(ZoneSourceRule::OffsetFollowsRules)
    );
    assert_eq!(
        run(&NoNames(BundledTzdb::new())),
        Err(ZoneSourceRule::PickerListSorted)
    );
}

#[test]
fn zone_name_is_the_one_name_type() {
    let berlin = TimeZoneName::parse("Europe/Berlin").unwrap();
    let z = BundledTzdb::new().zone(&berlin).unwrap();
    assert_eq!(z.iana_name(), Some(&berlin));
    assert_eq!(Zone::Utc.iana_name(), None);
}
