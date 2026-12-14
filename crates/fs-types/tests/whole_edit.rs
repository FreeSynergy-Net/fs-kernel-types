//! Whole edits: a whole is never touched by a `FieldEdit`, set and clear stay apart on the wire, unknown is refused.

use fs_kernel_types::{
    BasicRules, CheckedName, ChecksWhole, Edit, FieldChange, FieldDescription, FieldPath, Part,
    PartName, PartValue, Piece, RecordEdit, RecordIssue, RecordProblem, StandardName,
    TypeDescription, TypeProblem, ValueKind, ValueKindName, WholeChecks, WholeEdit, WholeValue,
    Written, types_capnp,
};

struct Paragraph {
    name: ValueKindName,
    standard: StandardName,
    parts: Vec<Part>,
}

impl ValueKind for Paragraph {
    fn name(&self) -> &ValueKindName {
        &self.name
    }
    fn standard(&self) -> &StandardName {
        &self.standard
    }
    fn parts(&self) -> &[Part] {
        &self.parts
    }
    fn check(&self, _written: &Written) -> Result<fs_kernel_types::Canonical, TypeProblem> {
        Err(TypeProblem::NotALeaf)
    }
}

impl ChecksWhole for Paragraph {
    fn check_whole(
        &self,
        value: &WholeValue,
        _field: &FieldDescription,
    ) -> Result<WholeValue, Vec<RecordIssue>> {
        Ok(value.clone())
    }
}

struct One(Paragraph);

impl WholeChecks for One {
    fn find(&self, name: &ValueKindName) -> Option<&dyn ChecksWhole> {
        (name == &self.0.name).then_some(&self.0 as &dyn ChecksWhole)
    }
}

fn kinds() -> One {
    let text = ValueKindName::parse("text").unwrap();
    One(Paragraph {
        name: ValueKindName::inline_text(),
        standard: StandardName::parse("ActivityStreams 2.0 content and tag").unwrap(),
        parts: vec![
            Part::inline(
                PartName::parse("text").unwrap(),
                text,
                fs_kernel_types::Count {
                    min: 0,
                    max: Some(1),
                },
            )
            .unwrap(),
        ],
    })
}

fn path() -> FieldPath {
    FieldPath::field(PartName::parse("note").unwrap())
}

fn value(part: &str) -> WholeValue {
    WholeValue::new(vec![PartValue::new(
        PartName::parse(part).unwrap(),
        vec![Piece::Leaf(Written::new("hi"))],
    )])
    .unwrap()
}

fn field() -> FieldDescription {
    FieldDescription::new("note", types_capnp::BasicType::InlineText)
}

fn problems(result: Result<WholeEdit, Vec<RecordIssue>>) -> Vec<RecordProblem> {
    result.unwrap_err().into_iter().map(|i| i.problem).collect()
}

#[test]
fn inline_text_has_one_name() {
    assert_eq!(ValueKindName::inline_text().as_str(), "InlineText");
}

#[test]
fn a_part_is_given_once() {
    let part = PartValue::new(PartName::parse("text").unwrap(), Vec::new());
    assert_eq!(
        WholeValue::new(vec![part.clone(), part]),
        Err(TypeProblem::NotInList)
    );
}

#[test]
fn a_whole_edit_is_refused_where_it_does_not_fit() {
    let set = WholeEdit::set(path(), ValueKindName::inline_text(), value("text"));
    assert!(set.check(&field(), &kinds()).is_ok());
    assert_eq!(
        problems(set.check(&field().read_only(), &kinds())),
        [RecordProblem::ReadOnly]
    );
    assert_eq!(
        problems(
            WholeEdit::set(path(), ValueKindName::inline_text(), value("extra"))
                .check(&field(), &kinds())
        ),
        [RecordProblem::UnknownField]
    );
    let clear = WholeEdit::clear(path(), ValueKindName::inline_text());
    assert_eq!(
        problems(clear.check(&field().required(), &kinds())),
        [RecordProblem::Missing]
    );
    let other = WholeEdit::clear(path(), ValueKindName::parse("Person").unwrap());
    assert_eq!(
        problems(other.check(&field(), &kinds())),
        [RecordProblem::WrongType]
    );
}

#[test]
fn a_field_edit_cannot_clear_a_whole() {
    let mut description = TypeDescription::new("Event", "fs-calendar", "RFC 8984", "event.type");
    description.fields = vec![field()];
    let rules = BasicRules::standard();
    let leaf = Edit::new().clear(&["note"], types_capnp::BasicType::InlineText);
    assert_eq!(
        leaf.check(&description, &rules).unwrap_err()[0].problem,
        RecordProblem::WrongType
    );
    let twice = RecordEdit::new()
        .change(WholeEdit::clear(path(), ValueKindName::inline_text()))
        .change(WholeEdit::clear(path(), ValueKindName::inline_text()));
    assert_eq!(
        twice.check(&description, &rules, &kinds()).unwrap_err()[0].problem,
        RecordProblem::DuplicatePath
    );
}

#[test]
fn set_empty_and_clear_stay_apart_on_the_wire_and_an_edit_never_drops_them() {
    let edit = RecordEdit::new()
        .change(WholeEdit::set(
            path(),
            ValueKindName::inline_text(),
            WholeValue::default(),
        ))
        .change(WholeEdit::clear(
            FieldPath::field(PartName::parse("other").unwrap()),
            ValueKindName::inline_text(),
        ));
    let mut message = capnp::message::Builder::new_default();
    edit.write(message.init_root());
    let reader = message
        .get_root_as_reader::<types_capnp::edit::Reader<'_>>()
        .unwrap();
    let back = RecordEdit::read(reader).unwrap();
    assert_eq!(back, edit);
    assert!(matches!(
        back.changes().next(),
        Some(FieldChange::Whole(w)) if w.value().is_some()
    ));
    assert!(Edit::read(reader).is_err());
}
