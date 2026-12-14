//! UN-2 card K1a and N1 (3d): the dimension of a `measure` is checked through the real edit path (`Edit::check`,
//! `RecordEdit::check`) and through the part of a composite kind (`Part::check_typed`), not only by the field unit.
//!
//! Pattern: Specification (the same rows as `measure_dimension_values.rs`, one level up).

#[path = "quantity_support/mod.rs"]
mod quantity_support;

use fs_kernel_types::{
    BasicRules, BasicType, CheckedName, DimensionName, Edit, FieldDescription, RecordEdit,
    RecordIssue, RecordProblem, TypeDescription, ValueKindName, WholeChecks, WholeKind, Written,
};
use fs_kernel_types::{ChecksWhole, ValueKind};
use quantity_support::registry;

struct NoWholes;

impl WholeChecks for NoWholes {
    fn find(&self, _name: &ValueKindName) -> Option<&dyn ChecksWhole> {
        None
    }
}

fn thing() -> TypeDescription {
    let weight = FieldDescription::new("weight", BasicType::Measure)
        .label("t.weight")
        .dimension(DimensionName::parse("mass").unwrap());
    TypeDescription::new("Thing", "p", "s", "thing").field(weight)
}

fn rules() -> BasicRules {
    BasicRules::standard().with_dimensions(registry())
}

fn weight(values: &[&str]) -> Edit {
    Edit::new().set(&["weight"], BasicType::Measure, values)
}

fn only(issues: Vec<RecordIssue>) -> RecordIssue {
    assert_eq!(issues.len(), 1, "{issues:?}");
    issues.into_iter().next().unwrap()
}

#[test]
fn edit_check_refuses_a_unit_of_another_dimension() {
    let issue = only(
        weight(&["12 iso4217:EUR"])
            .check(&thing(), &rules())
            .unwrap_err(),
    );
    assert_eq!((issue.field.as_str(), issue.index), ("weight", 0));
    assert_eq!(issue.problem, RecordProblem::WrongDimension);
}

#[test]
fn edit_check_accepts_and_writes_the_canonical_text() {
    let edit = weight(&[" 12  ucum:kg "])
        .check(&thing(), &rules())
        .unwrap();
    assert_eq!(edit.fields[0].values, ["12 ucum:kg"]);
}

#[test]
fn edit_check_refuses_closed_without_the_dimension_entry() {
    let issue = only(
        weight(&["12 ucum:kg"])
            .check(&thing(), &BasicRules::standard())
            .unwrap_err(),
    );
    assert_eq!(issue.problem, RecordProblem::DimensionUnknown);
}

#[test]
fn record_edit_check_says_the_same_and_names_the_second_value() {
    let edit = RecordEdit::new().change(weight(&["12 ucum:kg", "3 iso4217:EUR"]).fields[0].clone());
    let mut multi = thing();
    multi.fields[0].multiple = true;
    let issue = only(edit.check(&multi, &rules(), &NoWholes).unwrap_err());
    assert_eq!((issue.field.as_str(), issue.index), ("weight", 1));
    assert_eq!(issue.problem, RecordProblem::WrongDimension);
}

#[test]
fn a_part_of_a_composite_kind_keeps_the_dimension_of_its_field() {
    let kind = WholeKind::of(&thing()).unwrap();
    let part = &kind.parts()[0];
    assert_eq!(part.dimension().map(DimensionName::as_str), Some("mass"));
    let eur = Written::new("12 iso4217:EUR");
    assert_eq!(
        part.check_typed(&rules(), &eur).unwrap_err(),
        RecordProblem::WrongDimension
    );
    assert_eq!(
        part.check_typed(&BasicRules::standard(), &Written::new("12 ucum:kg"))
            .unwrap_err(),
        RecordProblem::DimensionUnknown
    );
    let ok = part
        .check_typed(&rules(), &Written::new(" 12  ucum:kg "))
        .unwrap();
    assert_eq!(ok.as_str(), "12 ucum:kg");
}

mod whole {
    use super::{rules, thing};
    use fs_kernel_types::types_capnp::BasicType;
    use fs_kernel_types::{
        BasicRules, Canonical, CheckedName, ChecksWhole, Count, DimensionName, FieldChange,
        FieldDescription, FieldPath, Part, PartName, PartValue, Piece, RecordEdit, RecordIssue,
        RecordProblem, StandardName, TypeProblem, ValueKind, ValueKindName, WholeChecks, WholeEdit,
        WholeValue, Written,
    };

    struct Amount {
        name: ValueKindName,
        standard: StandardName,
        parts: Vec<Part>,
    }

    impl ValueKind for Amount {
        fn name(&self) -> &ValueKindName {
            &self.name
        }
        fn standard(&self) -> &StandardName {
            &self.standard
        }
        fn parts(&self) -> &[Part] {
            &self.parts
        }
        fn check(&self, _written: &Written) -> Result<Canonical, TypeProblem> {
            Err(TypeProblem::NotALeaf)
        }
    }

    impl ChecksWhole for Amount {
        fn check_whole(
            &self,
            value: &WholeValue,
            _field: &FieldDescription,
        ) -> Result<WholeValue, Vec<RecordIssue>> {
            Ok(value.clone())
        }
    }

    impl WholeChecks for Amount {
        fn find(&self, name: &ValueKindName) -> Option<&dyn ChecksWhole> {
            (name == &self.name).then_some(self as &dyn ChecksWhole)
        }
    }

    fn amount() -> Amount {
        let weight = Part::inline(
            PartName::parse("weight").unwrap(),
            ValueKindName::basic(BasicType::Measure).unwrap(),
            Count {
                min: 0,
                max: Some(1),
            },
        )
        .unwrap()
        .with_dimension(DimensionName::parse("mass").unwrap())
        .unwrap();
        Amount {
            name: ValueKindName::inline_text(),
            standard: StandardName::parse("Test").unwrap(),
            parts: vec![weight],
        }
    }

    fn edit(text: &str) -> RecordEdit {
        let value = WholeValue::new(vec![PartValue::new(
            PartName::parse("weight").unwrap(),
            vec![Piece::Leaf(Written::new(text))],
        )])
        .unwrap();
        let path = FieldPath::field(PartName::parse("note").unwrap());
        RecordEdit::new().change(FieldChange::from(WholeEdit::set(
            path,
            ValueKindName::inline_text(),
            value,
        )))
    }

    fn description() -> fs_kernel_types::TypeDescription {
        let mut d = thing();
        d.fields = vec![FieldDescription::new("note", BasicType::InlineText)];
        d
    }

    #[test]
    fn a_measure_part_in_the_wrong_dimension_is_refused_by_a_record_edit() {
        let issues = edit("12 iso4217:EUR")
            .check(&description(), &rules(), &amount())
            .unwrap_err();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].field, "note/weight");
        assert_eq!(issues[0].problem, RecordProblem::WrongDimension);
        assert!(
            edit("12 ucum:kg")
                .check(&description(), &rules(), &amount())
                .is_ok()
        );
    }

    #[test]
    fn a_dimension_the_registry_lacks_is_refused_closed() {
        let issues = edit("12 ucum:kg")
            .check(&description(), &BasicRules::standard(), &amount())
            .unwrap_err();
        assert_eq!(issues[0].problem, RecordProblem::DimensionUnknown);
    }

    #[test]
    fn a_dimension_on_a_part_that_is_no_measure_is_refused_where_it_is_built() {
        let text = Part::inline(
            PartName::parse("note").unwrap(),
            ValueKindName::basic(BasicType::Text).unwrap(),
            Count {
                min: 0,
                max: Some(1),
            },
        )
        .unwrap();
        let got = text.with_dimension(DimensionName::parse("mass").unwrap());
        assert_eq!(got.unwrap_err(), TypeProblem::NotInList);
    }
}
