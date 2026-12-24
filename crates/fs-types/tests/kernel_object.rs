//! The root mechanism of `kernel-object`: names, anchor, floor list, high-water mark.

use std::collections::BTreeMap;

use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::kernel_object::{
    Anchor, ContentDigest, FINGERPRINT_LEN, Fingerprint, FloorFact, FloorList, HighEntry,
    HighWater, KernelName, Rollback, floor_encoding, reserves, same_name_folded,
};
use fs_kernel_types::{TypeProblem, floor_facts};

fn fp(n: u8) -> Fingerprint {
    Fingerprint::new(&[n; FINGERPRINT_LEN]).unwrap()
}

/// (name, version, digest byte) per entry.
fn mark(entries: &[(&str, &str, u8)], set: u8) -> HighWater {
    HighWater {
        entries: entries
            .iter()
            .map(|(n, v, d)| {
                let entry = HighEntry {
                    version: v.parse().unwrap(),
                    digest: ContentDigest::from_bytes([*d; 32]),
                };
                (KernelName::parse(n).unwrap(), entry)
            })
            .collect::<BTreeMap<_, _>>(),
        set_digest: ContentDigest::from_bytes([set; 32]),
    }
}

floor_facts! {
    pub const FACTS;
    const ROOTS = ("kernel.roots", "1.0.0", &[1; 32]);
    const GUARD = ("kernel.guard", "1.2.0", &[2; 32]);
    const ACTORS = ("kernel.actors-floor", "1.0.0", &[3; 32]);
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
fn only_the_primary_signs_entries() {
    let none = Anchor::new(fp(0xaa), None).unwrap();
    assert!(none.is_primary(&fp(0xaa)));
    assert!(!none.is_primary(&fp(0xbb)));
    assert!(none.second_key().is_none());
    let two = Anchor::new(fp(0xaa), Some(fp(0xbb))).unwrap();
    assert!(two.is_primary(&fp(0xaa)));
    assert!(
        !two.is_primary(&fp(0xbb)),
        "the second key never signs entries"
    );
    assert_eq!(two.primary(), &fp(0xaa));
}

#[test]
fn a_handover_needs_both_keys_and_a_second_key_none_never() {
    let none = Anchor::new(fp(0xaa), None).unwrap();
    let (a, b) = (fp(0xaa), fp(0xbb));
    assert!(!none.handover_signers_ok(Some(&a), Some(&b)));
    assert!(!none.handover_signers_ok(Some(&a), Some(&a)));
    assert!(!none.handover_signers_ok(None, None));
    let two = Anchor::new(fp(0xaa), Some(fp(0xbb))).unwrap();
    assert!(two.handover_signers_ok(Some(&a), Some(&b)));
    assert!(two.handover_signers_ok(Some(&b), Some(&a)));
    assert!(!two.handover_signers_ok(Some(&a), None));
    assert!(!two.handover_signers_ok(None, Some(&b)));
    assert!(!two.handover_signers_ok(Some(&a), Some(&a)));
    assert!(!two.handover_signers_ok(Some(&b), Some(&b)));
    assert!(!two.handover_signers_ok(Some(&a), Some(&fp(0xcc))));
}

#[test]
fn fingerprint_is_hex_and_exactly_32_bytes() {
    assert_eq!(fp(0x0a).to_string(), "0a".repeat(32));
    for n in [0, 1, 31, 33, 64] {
        assert_eq!(
            Fingerprint::new(&vec![1; n]).unwrap_err(),
            TypeProblem::KernelBadFingerprint
        );
    }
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
    twice.push(FloorFact::new("kernel.roots", "2.0.0", &[9; 32]));
    assert_eq!(
        FloorList::new(&twice).unwrap_err(),
        TypeProblem::KernelFloorName
    );
    let bad = [
        (
            FloorFact::new("roots", "1.0.0", &[1; 32]),
            TypeProblem::KernelBadName,
        ),
        (
            FloorFact::new("kernel.a", "one", &[1; 32]),
            TypeProblem::BadVersion,
        ),
        (
            FloorFact::new("kernel.a", "1.0.0", b"short"),
            TypeProblem::KernelBadFingerprint,
        ),
    ];
    for (fact, problem) in bad {
        assert_eq!(FloorList::new(&[fact]).unwrap_err(), problem);
    }
}

#[test]
fn the_encoding_is_stable_order_free_and_changes_with_every_fact() {
    let base = FloorList::new(FACTS).unwrap().encoding();
    assert_eq!(base, floor_encoding(FACTS));
    let reversed: Vec<_> = FACTS.iter().rev().copied().collect();
    assert_eq!(base, floor_encoding(&reversed));
    // the encoding is fixed: domain tag first
    assert!(base.as_bytes().starts_with(&[0, 0, 0, 0, 0, 0, 0, 18]));
    assert_eq!(&base.as_bytes()[8..26], b"fs-kernel-floor-v1");
    let changed = [
        [
            FloorFact::new("kernel.roots", "1.0.1", &[1; 32]),
            GUARD,
            ACTORS,
        ],
        [
            FloorFact::new("kernel.roots", "1.0.0", &[0x7f; 32]),
            GUARD,
            ACTORS,
        ],
        [
            FloorFact::new("kernel.rootz", "1.0.0", &[1; 32]),
            GUARD,
            ACTORS,
        ],
    ];
    for facts in changed {
        assert_ne!(base, floor_encoding(&facts));
    }
    assert_ne!(base, floor_encoding(&FACTS[..2]));
    // length prefixes: moving a byte between fields gives another digest
    let a = [FloorFact::new("kernel.ab", "1.0.0", &[7; 32])];
    let b = [FloorFact::new("kernel.a", "b1.0.0", &[7; 32])];
    assert_ne!(floor_encoding(&a), floor_encoding(&b));
}

#[test]
fn high_water_refuses_down_and_accepts_up() {
    let high = mark(&[("kernel.a", "1.2.0", 1), ("kernel.b", "2.0.0", 2)], 1);
    assert_eq!(high.check(&high), Ok(()));
    let newer = mark(
        &[
            ("kernel.a", "1.3.0", 7),
            ("kernel.b", "2.0.0", 2),
            ("kernel.c", "0.1.0", 3),
        ],
        2,
    );
    assert_eq!(high.check(&newer), Ok(()));
    let name = |n| KernelName::parse(n).unwrap();
    let older = mark(&[("kernel.a", "1.1.9", 1), ("kernel.b", "2.0.0", 2)], 3);
    assert_eq!(high.check(&older), Err(Rollback::Lower(name("kernel.a"))));
    let lower_set = mark(&[("kernel.a", "1.2.0", 1)], 4);
    assert_eq!(
        high.check(&lower_set),
        Err(Rollback::Missing(name("kernel.b")))
    );
    let swapped = mark(&[("kernel.a", "1.2.0", 1), ("kernel.b", "2.0.0", 2)], 9);
    assert_eq!(high.check(&swapped), Err(Rollback::SetChanged));
    assert_eq!(
        Rollback::SetChanged.problem().code(),
        "kernel-object.rollback"
    );
}

#[test]
fn a_same_version_swap_is_caught_per_entry_even_when_another_goes_up() {
    let high = mark(&[("kernel.a", "1.2.0", 1), ("kernel.b", "2.0.0", 2)], 1);
    // a goes UP; b keeps its version but its content (digest) is swapped
    let now = mark(&[("kernel.a", "1.3.0", 5), ("kernel.b", "2.0.0", 8)], 2);
    assert_eq!(
        high.check(&now),
        Err(Rollback::Changed(KernelName::parse("kernel.b").unwrap()))
    );
    // a same-version swap alone is caught too, with the set digest unchanged
    let alone = mark(&[("kernel.a", "1.2.0", 6), ("kernel.b", "2.0.0", 2)], 1);
    assert_eq!(
        high.check(&alone),
        Err(Rollback::Changed(KernelName::parse("kernel.a").unwrap()))
    );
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
        (
            TypeProblem::KernelBadFingerprint,
            "kernel-object.bad-fingerprint",
        ),
    ];
    for (problem, code) in words {
        assert_eq!(problem.code(), code);
    }
}

#[test]
fn an_anchor_refuses_a_second_key_equal_to_the_primary() {
    assert_eq!(
        Anchor::new(fp(0xaa), Some(fp(0xaa))).unwrap_err(),
        TypeProblem::KernelBadFingerprint,
        "so handover_signers_ok(p, p) can never be true: such an anchor does not exist"
    );
}

#[test]
fn a_content_digest_is_32_bytes_hex_and_not_a_fingerprint() {
    let d = ContentDigest::from_bytes([0x0a; 32]);
    assert_eq!(d.to_string(), "0a".repeat(32));
    assert_eq!(d.as_bytes(), &[0x0a; 32]);
    assert_eq!(format!("{d:?}"), format!("ContentDigest({d})"));
    assert_ne!(d, ContentDigest::from_bytes([0x0b; 32]));
}
