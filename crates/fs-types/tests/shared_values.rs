//! Rows of the shared small values (CUT-shared-values): `Revision`, `PageSize`, `PageRequest`, `Clock`, `Monotonic`.

use fs_kernel_types::{
    Clock, FixedClock, Monotonic, PageRequest, PageSize, Revision, SystemClock, SystemMonotonic,
    Utc,
};

#[test]
fn a_revision_counts_up_and_refuses_at_the_highest_number() {
    let first = Revision::read(7);
    assert_eq!(first.number(), 7);
    assert_eq!(first.next().map(Revision::number), Some(8));
    assert_eq!(Revision::read(u64::MAX).next(), None);
}

#[test]
fn a_page_size_clamps_and_a_zero_ask_gives_the_default() {
    let size = PageSize::new(10, 50);
    assert_eq!(size.of(0), 10);
    assert_eq!(size.of(20), 20);
    assert_eq!(size.of(u32::MAX), 50);
    assert_eq!(PageSize::new(0, 0).of(0), 1, "never fewer than one");
    assert_eq!(
        PageSize::new(99, 5).of(0),
        5,
        "the default is never above the max"
    );
    assert_eq!(
        (
            PageSize::standard().default_size(),
            PageSize::standard().max()
        ),
        (100, 500)
    );
}

#[test]
fn a_page_request_is_made_from_the_ask_and_the_size() {
    let page = PageRequest::asked(40, 0, PageSize::new(25, 100));
    assert_eq!((page.skip(), page.take()), (40, 25));
    assert_eq!(
        PageRequest::asked(0, 1000, PageSize::new(25, 100)).take(),
        100
    );
}

#[test]
fn a_fixed_clock_says_one_instant_and_the_system_clock_is_after_2020() {
    let day = Utc::from_millis(1_766_000_000_000);
    assert_eq!(FixedClock::at(day).now(), day);
    assert_eq!(FixedClock::at(day).now(), FixedClock::at(day).now());
    assert!(SystemClock.now() > Utc::from_millis(1_577_836_800_000));
}

#[test]
fn only_a_fixed_clock_is_pinned() {
    let day = Utc::from_millis(1_766_000_000_000);
    assert_eq!(FixedClock::at(day).pinned(), Some(day));
    assert_eq!(SystemClock.pinned(), None, "a running clock is not pinned");
}

#[test]
fn a_monotonic_clock_never_goes_back() {
    let clock = SystemMonotonic::start();
    let mut last = clock.elapsed();
    for _ in 0..1000 {
        let now = clock.elapsed();
        assert!(now >= last);
        last = now;
    }
}

#[test]
fn a_profile_can_lower_a_page_size_and_never_raise_it() {
    let shipped = PageSize::new(100, 500);
    let lower = shipped.lowered_to(PageSize::new(20, 50));
    assert_eq!((lower.default_size(), lower.max()), (20, 50));
    let wider = shipped.lowered_to(PageSize::new(1000, 9000));
    assert_eq!(wider, shipped, "a wider ask changes nothing");
    let mixed = shipped.lowered_to(PageSize::new(300, 50));
    assert_eq!(
        (mixed.default_size(), mixed.max()),
        (50, 50),
        "the default never passes the max"
    );
}
