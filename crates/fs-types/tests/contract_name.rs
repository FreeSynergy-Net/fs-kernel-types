//! `contract_name`: the form of a kind name, the type description that carries one, and the conformance check.

use fs_kernel_types::contract_name::{CheckedName, KIND_NAME_MAX, KindName};
use fs_kernel_types::{DescriptionProblem, TypeDescription, TypeProblem, TypeRegistry};

const GOOD: [&str; 6] = ["Person", "Task", "a", "scene.mesh", "A-b_c.1", "Z9"];

const BAD: [&str; 14] = [
    " Person", "Person ", "1a", ".a", "-a", "_a", "a b", "a/b", "a:b", "a\n", "a\0", "Persön",
    "Äa", "aé",
];

#[test]
fn kind_name_keeps_a_good_name_as_written() {
    let longest = "a".repeat(KIND_NAME_MAX);
    for text in GOOD.into_iter().chain([longest.as_str()]) {
        let name = KindName::parse(text).unwrap();
        assert_eq!(name.as_str(), text);
        assert_eq!(name.to_string(), text);
    }
}

#[test]
fn kind_name_refuses_what_is_no_name() {
    assert_eq!(KindName::parse(""), Err(TypeProblem::Empty));
    assert_eq!(KIND_NAME_MAX, 64);
    assert_eq!(KindName::parse(&"a".repeat(65)), Err(TypeProblem::TooLong));
    for text in BAD {
        assert_eq!(
            KindName::parse(text),
            Err(TypeProblem::Character),
            "{text:?}"
        );
    }
}

#[test]
fn kind_names_differ_by_case() {
    assert_ne!(
        KindName::parse("Person").unwrap(),
        KindName::parse("person").unwrap()
    );
}

fn description(name: &str) -> TypeDescription {
    TypeDescription::new(name, "fs-test", "RFC 9553", "thing")
}

#[test]
fn a_description_says_its_name_as_a_kind_name() {
    assert_eq!(
        description("Person").kind_name().unwrap().as_str(),
        "Person"
    );
    assert_eq!(description("a b").kind_name(), Err(TypeProblem::Character));
}

#[test]
fn the_registry_admits_no_type_whose_name_is_no_kind_name() {
    let longest = format!("A{}", "a".repeat(KIND_NAME_MAX - 1));
    let mut registry = TypeRegistry::new();
    registry.add(description(&longest)).unwrap();
    let longer = format!("{longest}a");
    assert_eq!(
        registry.add(description(&longer)).unwrap_err(),
        DescriptionProblem::BadName(longer.clone())
    );
    assert_eq!(registry.len(), 1);
    assert!(description(&longer).validate().is_err());
}

#[cfg(feature = "conformance")]
mod conformance {
    use super::{BAD, GOOD};
    use fs_kernel_types::TypeProblem;
    use fs_kernel_types::contract_name::{CheckedName, KindName, check_name};

    #[test]
    fn kind_name_passes_the_check_of_checked_names() {
        let bad: Vec<(&str, TypeProblem)> =
            BAD.iter().map(|t| (*t, TypeProblem::Character)).collect();
        assert_eq!(check_name::<KindName>(&GOOD, &bad), []);
    }

    /// A broken name: it trims, takes the empty text, and refuses `no` with the wrong problem.
    #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    struct Broken(String);

    impl CheckedName for Broken {
        fn parse(text: &str) -> Result<Self, TypeProblem> {
            match text {
                "no" => Err(TypeProblem::TooLong),
                "shown-other" => Ok(Self(text.to_owned())),
                _ => Ok(Self(text.trim().to_owned())),
            }
        }

        fn as_str(&self) -> &str {
            &self.0
        }
    }

    impl std::fmt::Display for Broken {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            if self.0 == "shown-other" {
                return f.write_str("other");
            }
            f.write_str(&self.0)
        }
    }

    #[test]
    fn the_check_names_every_broken_rule() {
        let found = check_name::<Broken>(
            &["fine", "no", " padded", "shown-other"],
            &[
                ("taken", TypeProblem::Character),
                ("no", TypeProblem::Character),
            ],
        );
        let found: Vec<(&str, &str)> = found.iter().map(|f| (f.rule, f.about.as_str())).collect();
        assert_eq!(
            found,
            [
                ("good-refused", "no"),
                ("changed", " padded"),
                ("changed", "shown-other"),
                ("bad-accepted", ""),
                ("bad-accepted", "taken"),
                ("wrong-problem", "no"),
            ]
        );
    }
}
