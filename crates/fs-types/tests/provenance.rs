//! `Provenance` and `PersonProfileRef`: every origin with a place keeps it, the one without keeps none; a profile ref keeps its IRI.

use fs_kernel_types::{BasicValue, Origin, PersonProfileRef, Provenance, Reference};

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

#[test]
fn a_person_profile_ref_keeps_its_iri_and_nothing_else() {
    let profile = PersonProfileRef::new(place());
    assert_eq!(profile.id(), &place());
    assert_eq!(profile, PersonProfileRef::new(place()));
}
