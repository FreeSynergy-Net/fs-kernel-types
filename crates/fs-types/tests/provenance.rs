//! `Provenance`: every origin with a place keeps it, the one without keeps none.

use fs_types::{BasicValue, Origin, Provenance, Reference};

fn place() -> Reference {
    Reference::parse("https://example.org/connections/1").expect("a reference")
}

#[test]
fn an_origin_with_a_place_keeps_it() {
    for (made, origin) in [
        (Provenance::connection(place()), Origin::Connection),
        (Provenance::file(place()), Origin::File),
        (Provenance::group_join(place()), Origin::GroupJoin),
    ] {
        assert_eq!(made.origin(), origin);
        assert_eq!(made.place(), Some(&place()));
    }
}

#[test]
fn made_by_me_has_no_place() {
    let own = Provenance::made_by_me();
    assert_eq!(own.origin(), Origin::MadeByMe);
    assert_eq!(own.place(), None);
}

#[test]
fn two_origins_of_one_place_differ() {
    assert_ne!(Provenance::connection(place()), Provenance::file(place()));
}
