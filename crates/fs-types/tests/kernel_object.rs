//! The root mechanism of `kernel-object`: names, anchor, floor list, high-water mark.

use std::collections::BTreeMap;

use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::kernel_object::{
    Anchor, Fingerprint, FloorFact, FloorList, HighWater, KernelName, Rollback, floor_digest,
    reserves, same_name_folded,
};
use fs_kernel_types::{TypeProblem, floor_facts};

fn fp(b: &[u8]) -> Fingerprint {
    Fingerprint::new(b).unwrap()
}

fn mark(entries: &[(&str, &str)], digest: u8) -> HighWater {
    HighWater {
        versions: entries
            .iter()
            .map(|(n, v)| (KernelName::parse(n).unwrap(), v.parse().unwrap()))
            .collect::<BTreeMap<_, _>>(),
        set_digest: fp(&[digest]),
    }
}

floor_facts! {
    pub const FACTS;
    const ROOTS = ("kernel.roots", "1.0.0", b"\x01");
    const GUARD = ("kernel.guard", "1.2.0", b"\x02");
    const ACTORS = ("kernel.actors-floor", "1.0.0", b"\x03");
}

#[test]
fn kernel_name_takes_only_its_namespace() {
    assert!(KernelName::parse("kernel.roots").is_ok());
    assert!(KernelName::parse("kernel.a.b-2").is_ok());
    for bad in [
        "roots",
        "kernels.roots",
        "kernel",
        "kernel.",
        "kernel..a",
        "kernel.1a",
        "run.x",
    ] {
        assert_eq!(
            KernelName::parse(bad).unwrap_err(),
            TypeProblem::KernelBadName,
            "{bad}"
        );
    }
    assert_eq!(KernelName::parse("").unwrap_err(), TypeProblem::Empty);
}

#[test]
fn look_alike_names_are_refused() {
    // capital I for a small l, a capital letter, a non-ASCII letter
    for bad in ["kernel.KerneIObject", "kernel.Roots", "kernel.r\u{43e}ots"] {
        assert_eq!(
            KernelName::parse(bad).unwrap_err(),
            TypeProblem::KernelBadName,
            "{bad}"
        );
    }
    assert!(same_name_folded("Kernel.Roots", "kernel.roots"));
    assert!(!same_name_folded(
        "kernel.kerneiobject",
        "kernel.kernelobject"
    ));
}

#[test]
fn a_prefix_reserves_by_whole_segment() {
    assert!(reserves("run", "run"));
    assert!(reserves("run", "run.x"));
    assert!(reserves("run", "RUN.x"));
    assert!(!reserves("run", "runner.x"));
    assert!(!reserves("run", "ru"));
    assert!(!reserves("", "run"));
    assert!(!reserves("run", "r\u{e9}n.x"));
}

#[test]
fn second_key_none_is_not_any_key() {
    let anchor = Anchor {
        primary: fp(b"\xaa"),
        second_key: None,
    };
    assert!(anchor.is_anchor_key(&fp(b"\xaa")));
    assert!(!anchor.is_anchor_key(&fp(b"\xbb")));
    assert!(!anchor.has_second_key());
    let two = Anchor {
        second_key: Some(fp(b"\xbb")),
        ..anchor
    };
    assert!(two.is_anchor_key(&fp(b"\xbb")) && !two.is_anchor_key(&fp(b"\xcc")));
}

#[test]
fn fingerprint_is_hex_and_never_empty() {
    assert_eq!(fp(&[0x0a, 0xff]).to_string(), "0aff");
    assert_eq!(Fingerprint::new(&[]).unwrap_err(), TypeProblem::Empty);
}

#[test]
fn the_list_is_the_facts_row_of_the_macro() {
    assert_eq!(FACTS, [ROOTS, GUARD, ACTORS]);
    let list = FloorList::new(FACTS).unwrap();
    let names: Vec<_> = list.facts().iter().map(|f| f.name).collect();
    assert_eq!(
        names,
        ["kernel.actors-floor", "kernel.guard", "kernel.roots"]
    );
    assert!(list.has_name("Kernel.GUARD"));
    assert!(!list.has_name("kernel.other"));
}

#[test]
fn floor_names_clash_case_folded_and_facts_are_checked() {
    let mut twice = FACTS.to_vec();
    twice.push(FloorFact::new("kernel.roots", "2.0.0", b"\x09"));
    assert_eq!(
        FloorList::new(&twice).unwrap_err(),
        TypeProblem::KernelFloorName
    );
    let bad = [
        (
            FloorFact::new("roots", "1.0.0", b"\x01"),
            TypeProblem::KernelBadName,
        ),
        (
            FloorFact::new("kernel.a", "one", b"\x01"),
            TypeProblem::BadVersion,
        ),
        (FloorFact::new("kernel.a", "1.0.0", b""), TypeProblem::Empty),
    ];
    for (fact, problem) in bad {
        assert_eq!(FloorList::new(&[fact]).unwrap_err(), problem);
    }
}

#[test]
fn the_digest_is_stable_order_free_and_changes_with_every_fact() {
    let base = FloorList::new(FACTS).unwrap().digest();
    assert_eq!(base, floor_digest(FACTS));
    let reversed: Vec<_> = FACTS.iter().rev().copied().collect();
    assert_eq!(base, floor_digest(&reversed));
    // the encoding is fixed: domain tag first
    assert!(base.as_bytes().starts_with(&[0, 0, 0, 0, 0, 0, 0, 18]));
    assert_eq!(&base.as_bytes()[8..26], b"fs-kernel-floor-v1");
    let changed = [
        [
            FloorFact::new("kernel.roots", "1.0.1", b"\x01"),
            GUARD,
            ACTORS,
        ],
        [
            FloorFact::new("kernel.roots", "1.0.0", b"\x7f"),
            GUARD,
            ACTORS,
        ],
        [
            FloorFact::new("kernel.rootz", "1.0.0", b"\x01"),
            GUARD,
            ACTORS,
        ],
    ];
    for facts in changed {
        assert_ne!(base, floor_digest(&facts));
    }
    assert_ne!(base, floor_digest(&FACTS[..2]));
    // length prefixes: moving a byte between fields gives another digest
    let a = [FloorFact::new("kernel.ab", "1.0.0", b"c")];
    let b = [FloorFact::new("kernel.a", "1.0.0", b"bc")];
    assert_ne!(floor_digest(&a), floor_digest(&b));
}

#[test]
fn high_water_refuses_down_and_accepts_up() {
    let high = mark(&[("kernel.a", "1.2.0"), ("kernel.b", "2.0.0")], 1);
    assert_eq!(high.check(&high), Ok(()));
    let newer = mark(
        &[
            ("kernel.a", "1.3.0"),
            ("kernel.b", "2.0.0"),
            ("kernel.c", "0.1.0"),
        ],
        2,
    );
    assert_eq!(high.check(&newer), Ok(()));
    let older = mark(&[("kernel.a", "1.1.9"), ("kernel.b", "2.0.0")], 3);
    let name = KernelName::parse("kernel.a").unwrap();
    assert_eq!(high.check(&older), Err(Rollback::Lower(name)));
    let lower_set = mark(&[("kernel.a", "1.2.0")], 4);
    let gone = KernelName::parse("kernel.b").unwrap();
    assert_eq!(high.check(&lower_set), Err(Rollback::Missing(gone)));
    let swapped = mark(&[("kernel.a", "1.2.0"), ("kernel.b", "2.0.0")], 9);
    assert_eq!(high.check(&swapped), Err(Rollback::Changed));
    assert_eq!(Rollback::Changed.problem().code(), "kernel-object.rollback");
}

#[test]
fn the_problem_words_are_stable() {
    let words = [
        (TypeProblem::KernelUnsigned, "kernel-object.unsigned"),
        (TypeProblem::KernelRelabelled, "kernel-object.relabelled"),
        (TypeProblem::KernelFloorName, "kernel-object.floor-name"),
        (TypeProblem::KernelThirdParty, "kernel-object.third-party"),
        (TypeProblem::KernelRollback, "kernel-object.rollback"),
        (TypeProblem::KernelVersionSkew, "kernel-object.version-skew"),
        (TypeProblem::KernelBadName, "kernel-object.bad-name"),
    ];
    for (problem, code) in words {
        assert_eq!(problem.code(), code);
    }
}
