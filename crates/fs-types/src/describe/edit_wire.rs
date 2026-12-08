//! `Edit` on the wire: `types.capnp` `Edit` and `FieldEdit`.
//!
//! Pattern: Adapter between the generated reader/builder and the plain structs, as `wire`.

use crate::types_capnp::{BasicType, edit, field_edit};

use super::{Edit, FieldEdit};

fn len(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

pub(super) fn write_field_edit(f: &FieldEdit, mut fb: field_edit::Builder<'_>) {
    fb.set_basic(f.basic);
    let mut path = fb.reborrow().init_path(len(f.path.len()));
    for (j, s) in (0..).zip(&f.path) {
        path.set(j, s.as_str());
    }
    let mut values = fb.init_values(len(f.values.len()));
    for (j, s) in (0..).zip(&f.values) {
        values.set(j, s.as_str());
    }
}

pub(super) fn read_field_edit(f: field_edit::Reader<'_>) -> capnp::Result<FieldEdit> {
    let texts = |l: capnp::text_list::Reader<'_>| -> capnp::Result<Vec<String>> {
        l.iter().map(|t| Ok(t?.to_string()?)).collect()
    };
    Ok(FieldEdit {
        path: texts(f.get_path()?)?,
        basic: f.get_basic().unwrap_or(BasicType::Unknown),
        values: texts(f.get_values()?)?,
    })
}

impl Edit {
    /// Write into a builder.
    pub fn write(&self, b: edit::Builder<'_>) {
        let mut list = b.init_fields(len(self.fields.len()));
        for (i, f) in (0..).zip(&self.fields) {
            write_field_edit(f, list.reborrow().get(i));
        }
    }

    /// Read from a reader. A basic type this version does not know reads as `unknown`.
    ///
    /// # Errors
    /// A text that is not valid UTF-8, a damaged message, or changes of wholes: an `Edit` cannot carry them, so they
    /// are never dropped in silence (read a [`super::RecordEdit`]).
    pub fn read(r: edit::Reader<'_>) -> capnp::Result<Self> {
        if !r.get_changes()?.is_empty() {
            return Err(capnp::Error::failed(
                "edit: holds changes this reader cannot carry".into(),
            ));
        }
        let mut fields = Vec::new();
        for f in r.get_fields()? {
            fields.push(read_field_edit(f)?);
        }
        Ok(Self { fields })
    }
}
