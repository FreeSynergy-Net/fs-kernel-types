//! `Gtin` (TP-1, review T1 and P1): the rows G1 to G4.
//!
//! Pattern: Specification (the rows of the review; each row has one red proof by a hand mutant, see the CHANGELOG).

use fs_kernel_types::{BasicRules, BasicType, BasicValue, Gtin, GtinScope, TypeProblem};

fn gtin(text: &str) -> Gtin {
    Gtin::parse(text).unwrap()
}

/// G1: examples of the four lengths pass (GS1 published examples; the primary text is card G-P1).
#[test]
fn g1_the_examples_of_all_four_lengths_pass() {
    for text in [
        "96385074",
        "036000291452",
        "4006381333931",
        "10614141000415",
    ] {
        assert_eq!(gtin(text).to_string(), text);
    }
}

/// G2: a wrong check digit is refused with its own reason; a wrong shape with another.
#[test]
fn g2_a_wrong_check_digit_is_refused_with_a_typed_reason() {
    assert_eq!(
        Gtin::parse("4006381333932"),
        Err(TypeProblem::BadGtinCheckDigit)
    );
    assert_eq!(Gtin::parse("96385075"), Err(TypeProblem::BadGtinCheckDigit));
    assert_eq!(Gtin::parse("40063813339"), Err(TypeProblem::BadGtin));
    assert_eq!(Gtin::parse("40063813339a1"), Err(TypeProblem::BadGtin));
    assert_eq!(Gtin::parse("4006 3813 33931"), Err(TypeProblem::BadGtin));
    assert_eq!(Gtin::parse("  "), Err(TypeProblem::Empty));
    assert_eq!(TypeProblem::BadGtinCheckDigit.code(), "gtin.check-digit");
}

/// G3: the 8, 12, 13 and 14 digit forms of one number are one value, shown in the shortest form.
#[test]
fn g3_the_forms_of_one_number_compare_equal() {
    let long = gtin("00012345678905");
    for text in ["012345678905", "0012345678905"] {
        assert_eq!(gtin(text), long);
    }
    assert_eq!(long.to_string(), "012345678905");
    assert_eq!(long.digits14(), "00012345678905");
    assert_eq!(gtin(" 012345678905 ").canonical(), "012345678905");
    assert_eq!(gtin("00000096385074"), gtin("96385074"));
    assert_ne!(gtin("4006381333931"), gtin("036000291452"));
}

/// G4: a restricted circulation number says so (P1); an ordinary one is global.
#[test]
fn g4_restricted_circulation_numbers_tell_their_scope() {
    let restricted = [
        "0212345678909",
        "0412345678903",
        "0512345678900",
        "2012345678903",
        "9812345678902",
        "9912345678909",
        "212345678909",
        "10212345678906",
        "02345673",
        "21234569",
    ];
    for text in restricted {
        assert_eq!(gtin(text).scope(), GtinScope::Restricted, "{text}");
    }
    for text in [
        "4006381333931",
        "036000291452",
        "3012345678902",
        "312345678906",
        "96385074",
        "31234566",
        "10614141000415",
    ] {
        assert_eq!(gtin(text).scope(), GtinScope::Global, "{text}");
    }
    assert_eq!(GtinScope::Restricted.word(), "restricted");
}

/// G5: a GTIN-8 and its GTIN-14 wrappers (any indicator digit) agree on the scope.
#[test]
fn g5_a_gtin8_and_its_gtin14_wrapper_agree() {
    // RCN-8 `01234565` (first digit 0) and `21234569` (first digit 2): restricted alone and wrapped with other indicators.
    for text in [
        "01234565",
        "00000001234565",
        "10000001234562",
        "30000001234566",
        "21234569",
        "10000021234566",
    ] {
        assert_eq!(gtin(text).scope(), GtinScope::Restricted, "{text}");
    }
    // An ordinary GTIN-8 (`96385074`) stays global alone and wrapped.
    for text in ["96385074", "00000096385074", "10000096385071"] {
        assert_eq!(gtin(text).scope(), GtinScope::Global, "{text}");
    }
}

#[test]
fn the_basic_type_gtin_is_in_the_rules() {
    let rules = BasicRules::standard();
    assert_eq!(<Gtin as BasicValue>::KIND, BasicType::Gtin);
    assert_eq!(
        rules.check(BasicType::Gtin, "4006381333931", &[]).unwrap(),
        "4006381333931"
    );
    assert_eq!(
        rules.check(BasicType::Gtin, "4006381333932", &[]),
        Err(TypeProblem::BadGtinCheckDigit)
    );
}
