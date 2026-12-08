//! Whole values, whole edits and changed fields on the wire.
//!
//! Pattern: Adapter between the generated reader/builder and the plain structs, as `edit_wire`.

use super::edit_wire::{read_field_edit, write_field_edit};
use super::{FieldChange, FieldPath, PartValue, Piece, WholeEdit, WholeValue};
use crate::types_capnp::{field_change, piece, whole_edit, whole_value};
use crate::value_kind::{PartName, ValueKindName, Written};
use crate::{CheckedName, TypeProblem};

/// Deepest nesting of wholes that is read: a floor against a message built to exhaust the stack.
const DEPTH_MAX: usize = 16;

fn len(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn bad(problem: TypeProblem) -> capnp::Error {
    capnp::Error::failed(format!("whole value: {problem:?}"))
}

fn write_value(value: &WholeValue, builder: whole_value::Builder<'_>) {
    let mut parts = builder.init_parts(len(value.parts().len()));
    for (i, part) in (0..).zip(value.parts()) {
        let mut b = parts.reborrow().get(i);
        b.set_name(part.name().as_str());
        let mut pieces = b.init_pieces(len(part.pieces().len()));
        for (j, one) in (0..).zip(part.pieces()) {
            let mut p = pieces.reborrow().get(j);
            match one {
                Piece::Leaf(text) => p.set_leaf(text.as_str()),
                Piece::Whole(inner) => write_value(inner, p.init_whole()),
            }
        }
    }
}

fn read_value(reader: whole_value::Reader<'_>, depth: usize) -> capnp::Result<WholeValue> {
    if depth >= DEPTH_MAX {
        return Err(capnp::Error::failed("whole value: nested too deep".into()));
    }
    let mut parts = Vec::new();
    for part in reader.get_parts()? {
        let name = PartName::parse(part.get_name()?.to_str()?).map_err(bad)?;
        let mut pieces = Vec::new();
        for one in part.get_pieces()? {
            pieces.push(match one.which()? {
                piece::Leaf(text) => Piece::Leaf(Written::new(text?.to_str()?)),
                piece::Whole(inner) => Piece::Whole(read_value(inner?, depth + 1)?),
            });
        }
        parts.push(PartValue::new(name, pieces));
    }
    WholeValue::new(parts).map_err(bad)
}

impl WholeEdit {
    /// Write into a builder. A value that is set stays set even when it has no part; only a clear leaves it out.
    pub fn write(&self, mut builder: whole_edit::Builder<'_>) {
        builder
            .reborrow()
            .init_path(1)
            .set(0, self.path().field_name().as_str());
        builder.set_kind(self.kind().as_str());
        if let Some(value) = self.value() {
            write_value(value, builder.init_value());
        }
    }

    /// Read from a reader.
    ///
    /// # Errors
    /// A damaged message, a path of other than one step, a bad name or a value nested too deep.
    pub fn read(reader: whole_edit::Reader<'_>) -> capnp::Result<Self> {
        let path = reader.get_path()?;
        if path.len() != 1 {
            return Err(capnp::Error::failed("whole edit: path is one field".into()));
        }
        let path = FieldPath::field(PartName::parse(path.get(0)?.to_str()?).map_err(bad)?);
        let kind = ValueKindName::parse(reader.get_kind()?.to_str()?).map_err(bad)?;
        Ok(if reader.has_value() {
            Self::set(path, kind, read_value(reader.get_value()?, 0)?)
        } else {
            Self::clear(path, kind)
        })
    }
}

impl FieldChange {
    /// Write into a builder.
    pub fn write(&self, builder: field_change::Builder<'_>) {
        match self {
            Self::Leaf(edit) => write_field_edit(edit, builder.init_leaf()),
            Self::Whole(edit) => edit.write(builder.init_whole()),
        }
    }

    /// Read from a reader.
    ///
    /// # Errors
    /// A damaged message, or a union member this version does not know.
    pub fn read(reader: field_change::Reader<'_>) -> capnp::Result<Self> {
        Ok(match reader.which()? {
            field_change::Leaf(edit) => Self::Leaf(read_field_edit(edit?)?),
            field_change::Whole(edit) => Self::Whole(WholeEdit::read(edit?)?),
        })
    }
}
