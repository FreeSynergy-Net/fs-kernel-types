//! Descriptions on the wire: `types.capnp` ⇄ Rust.
//!
//! Pattern: Adapter between the generated reader/builder types and the plain structs. A kind or command kind this
//! version does not know reads as `unknown` (the schema's promise); a text that is not UTF-8 is an error.

use super::{AllowedMarks, Targets};
use crate::contract_name::MarkName;
use crate::types_capnp::{
    BasicType, CommandKind, Lineage, command_description, field_description, type_description,
};
use crate::{CheckedName, DimensionName, KindName, ValueKindName};
use capnp::struct_list;

use super::{
    CommandDescription, DescriptionProblem, FieldDescription, TypeDescription, TypeRegistry,
};

fn write_field(f: &FieldDescription, mut b: field_description::Builder<'_>) {
    b.set_name(&f.name);
    b.set_basic(f.basic);
    b.set_required(f.required);
    b.set_multiple(f.multiple);
    b.set_read_only(f.read_only);
    b.set_label(&f.label);
    b.set_target(&f.target);
    if let Some(d) = &f.dimension {
        b.set_dimension(d.as_str());
    }
    let mut marks = b.reborrow().init_marks(len(f.marks.names().len()));
    for (i, m) in (0..).zip(f.marks.names()) {
        marks.set(i, m.as_str());
    }
    let mut targets = b.reborrow().init_targets(len(f.targets.kinds().len()));
    for (i, t) in (0..).zip(f.targets.kinds()) {
        targets.set(i, t.as_str());
    }
    let mut list = b.init_choices(u32::try_from(f.choices.len()).unwrap_or(u32::MAX));
    for (i, c) in (0..).zip(&f.choices) {
        list.set(i, c.as_str());
    }
}

fn read_field(r: field_description::Reader<'_>) -> capnp::Result<FieldDescription> {
    let mut choices = Vec::new();
    for c in r.get_choices()? {
        choices.push(c?.to_string()?);
    }
    let bad = |p: crate::TypeProblem| capnp::Error::failed(format!("field description: {p:?}"));
    let mut marks = Vec::new();
    for m in r.get_marks()? {
        marks.push(MarkName::parse(m?.to_str()?).map_err(bad)?);
    }
    let mut targets = Vec::new();
    for t in r.get_targets()? {
        targets.push(ValueKindName::parse(t?.to_str()?).map_err(bad)?);
    }
    // Fail closed: a dimension name that is no `DimensionName` is an error, never a silent free unit.
    let dimension = match r.get_dimension()?.to_str()? {
        "" => None,
        text => Some(DimensionName::parse(text).map_err(bad)?),
    };
    Ok(FieldDescription {
        dimension,
        marks: AllowedMarks::of(marks),
        targets: Targets::of(targets).map_err(bad)?,
        name: r.get_name()?.to_string()?,
        basic: r.get_basic().unwrap_or(BasicType::Unknown),
        read_only: r.get_read_only(),
        required: r.get_required(),
        multiple: r.get_multiple(),
        label: r.get_label()?.to_string()?,
        target: r.get_target()?.to_string()?,
        choices,
    })
}

fn write_fields(
    fields: &[FieldDescription],
    mut list: struct_list::Builder<'_, field_description::Owned>,
) {
    for (i, f) in (0..).zip(fields) {
        write_field(f, list.reborrow().get(i));
    }
}

fn read_fields(
    list: struct_list::Reader<'_, field_description::Owned>,
) -> capnp::Result<Vec<FieldDescription>> {
    list.iter().map(read_field).collect()
}

fn len(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl TypeDescription {
    /// Write into a builder.
    pub fn write(&self, mut b: type_description::Builder<'_>) {
        b.set_name(&self.name);
        b.set_program(&self.program);
        b.set_standard(&self.standard);
        b.set_label(&self.label);
        write_fields(
            &self.fields,
            b.reborrow().init_fields(len(self.fields.len())),
        );
        if !self.extends.is_empty() {
            let mut parents = b.reborrow().init_extends(len(self.extends.len()));
            for (i, parent) in (0..).zip(&self.extends) {
                parents.set(i, parent.as_str());
            }
        }
        if self.lineage == Lineage::Single {
            b.set_lineage(Lineage::Single);
        }
        let mut cmds = b.init_commands(len(self.commands.len()));
        for (i, c) in (0..).zip(&self.commands) {
            let mut cb = cmds.reborrow().get(i);
            cb.set_name(&c.name);
            cb.set_kind(c.kind);
            cb.set_label(&c.label);
            cb.set_supported(c.supported);
            write_fields(&c.input, cb.reborrow().init_input(len(c.input.len())));
            write_fields(&c.result, cb.init_result(len(c.result.len())));
        }
    }

    /// Read from a reader.
    ///
    /// # Errors
    /// A text that is not valid UTF-8 or a damaged message.
    pub fn read(r: type_description::Reader<'_>) -> capnp::Result<Self> {
        let mut commands = Vec::new();
        for c in r.get_commands()? {
            commands.push(read_command(c)?);
        }
        // Parent names are parsed once, here at the edge; the fields are already resolved, so nothing resolves again.
        let mut extends = Vec::new();
        for parent in r.get_extends()? {
            let text = parent?.to_str()?;
            extends.push(KindName::parse(text).map_err(|_| {
                capnp::Error::failed(DescriptionProblem::BadName(text.to_owned()).to_string())
            })?);
        }
        Ok(Self {
            name: r.get_name()?.to_string()?,
            program: r.get_program()?.to_string()?,
            standard: r.get_standard()?.to_string()?,
            label: r.get_label()?.to_string()?,
            fields: read_fields(r.get_fields()?)?,
            commands,
            extends,
            lineage: r.get_lineage().unwrap_or(Lineage::Many),
        })
    }
}

fn read_command(c: command_description::Reader<'_>) -> capnp::Result<CommandDescription> {
    Ok(CommandDescription {
        name: c.get_name()?.to_string()?,
        kind: c.get_kind().unwrap_or(CommandKind::Unknown),
        label: c.get_label()?.to_string()?,
        supported: c.get_supported(),
        input: read_fields(c.get_input()?)?,
        result: read_fields(c.get_result()?)?,
    })
}

impl TypeRegistry {
    /// Write all descriptions (the answer of `TypeCatalog.describe`).
    pub fn write(&self, mut list: struct_list::Builder<'_, type_description::Owned>) {
        for (i, t) in (0..).zip(self.iter()) {
            t.write(list.reborrow().get(i));
        }
    }

    /// Read a list of descriptions into a registry, validating each.
    ///
    /// # Errors
    /// A damaged message, or a description that does not validate (the defect is the message of the error).
    pub fn read(list: struct_list::Reader<'_, type_description::Owned>) -> capnp::Result<Self> {
        let mut reg = Self::new();
        for t in list {
            reg.add_read(TypeDescription::read(t)?)
                .map_err(|p| capnp::Error::failed(p.to_string()))?;
        }
        Ok(reg)
    }
}
