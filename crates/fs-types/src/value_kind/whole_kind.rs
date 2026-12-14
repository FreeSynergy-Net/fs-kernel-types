//! The whole: a type description as a value kind, parsed once.
//!
//! Pattern: Composite (composite node) - the parts come from the fields: a `reference` with a `target` is a part of the
//! target kind that is `Referred` (without a target: of the kind `reference`, also `Referred`); every other field is
//! `Inline` (an `inlineText` field as a part of the whole `InlineText`); `required` and `multiple` give the count. A basic type this version does not know reads as `text`, as
//! [`BasicRules`](crate::BasicRules) does.

use super::{
    Canonical, Choices, Count, Part, PartName, StandardName, ValueKind, ValueKindName, Written,
};
use crate::describe::FieldDescription;
use crate::types_capnp::BasicType;
use crate::{CheckedName, TypeDescription, TypeProblem};

/// Pattern: Value Object (composite node) - what a [`TypeDescription`] says about its kind, every name checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WholeKind {
    name: ValueKindName,
    standard: StandardName,
    parts: Vec<Part>,
}

impl WholeKind {
    /// The kind a description declares. It parses names; it does not replace
    /// [`TypeDescription::validate`] (a [`TypeRegistry`](crate::TypeRegistry) does both when it admits).
    ///
    /// # Errors
    /// The name, the standard, a part name, a target or a list of choices does not have its form.
    pub fn of(description: &TypeDescription) -> Result<Self, TypeProblem> {
        Ok(Self {
            name: ValueKindName::whole(&description.kind_name()?)?,
            standard: StandardName::parse(&description.standard)?,
            parts: description
                .fields
                .iter()
                .map(part_of)
                .collect::<Result<_, _>>()?,
        })
    }
}

fn part_of(field: &FieldDescription) -> Result<Part, TypeProblem> {
    let name = PartName::parse(&field.name)?;
    let count = Count {
        min: u32::from(field.required),
        max: (!field.multiple).then_some(1),
    };
    let basic = if BasicType::ALL.contains(&field.basic) {
        field.basic
    } else {
        BasicType::Text
    };
    let leaf = ValueKindName::basic(basic).ok_or(TypeProblem::NotInList)?;
    match basic {
        BasicType::Choice => {
            Part::choice(name, count, Choices::of(&field.choices)?).ok_or(TypeProblem::NotInList)
        }
        BasicType::Reference if field.target.is_empty() => Part::referred(name, leaf, count),
        BasicType::Reference => Part::referred(name, ValueKindName::parse(&field.target)?, count),
        BasicType::InlineText => Part::inline(name, ValueKindName::inline_text(), count),
        BasicType::Measure => {
            let part = Part::inline(name, leaf, count)?;
            match &field.dimension {
                Some(dimension) => part.with_dimension(dimension.clone()),
                None => Ok(part),
            }
        }
        _ if field.dimension.is_some() => Err(TypeProblem::NotInList),
        _ => Part::inline(name, leaf, count),
    }
}

impl ValueKind for WholeKind {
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
