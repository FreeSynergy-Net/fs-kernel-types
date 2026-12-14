//! `TypeDescription`: a data type with its fields and commands.
//!
//! Pattern: Value object, built with a Builder-style chain; checked by `validate` before it goes into the registry.

use super::{CommandDescription, FieldDescription};
use crate::types_capnp::Lineage;
use crate::{CheckedName, KindName};

/// What a program tells the world about one data type it owns. Mirrors `TypeDescription` of `types.capnp`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TypeDescription {
    /// Name, unique across programs: `Person`.
    pub name: String,
    /// Owner program (ADR 0050): `fs-people`.
    pub program: String,
    /// The standard it follows: `RFC 9553 Card`.
    pub standard: String,
    /// Translation key of the type.
    pub label: String,
    /// The fields.
    pub fields: Vec<FieldDescription>,
    /// The commands.
    pub commands: Vec<CommandDescription>,
    /// The parents this description was resolved from, in listed order. Set only by resolution (`TypeRegistry::resolve`).
    pub(super) extends: Vec<KindName>,
    /// Whether this kind or an ancestor takes ONE parent only. Set only by resolution, read by [`Self::lineage`].
    pub(super) lineage: Lineage,
}

impl TypeDescription {
    /// A type with no fields and no commands yet.
    #[must_use]
    pub fn new(name: &str, program: &str, standard: &str, label: &str) -> Self {
        Self {
            name: name.to_owned(),
            program: program.to_owned(),
            standard: standard.to_owned(),
            label: label.to_owned(),
            fields: Vec::new(),
            commands: Vec::new(),
            extends: Vec::new(),
            lineage: Lineage::Many,
        }
    }

    /// The parents this description was resolved from, in listed order; empty for a kind with none. Its fields and
    /// commands are ALWAYS the resolved ones (parents' parts first, then its own).
    #[must_use]
    pub fn parents(&self) -> &[KindName] {
        &self.extends
    }

    /// Whether kinds below this one may take only ONE parent (`Single`, inherited from an ancestor such as `Profile`) or
    /// several (`Many`, the default). The resolver enforces it once ([`DescriptionProblem::SecondParent`](super::DescriptionProblem)).
    #[must_use]
    pub fn lineage(&self) -> Lineage {
        self.lineage
    }

    /// The one comparison of a type name with a kind name (D11): whether this description is the kind `kind`.
    #[must_use]
    pub fn is_kind(&self, kind: &KindName) -> bool {
        self.name == kind.as_str()
    }

    /// Add a field.
    #[must_use]
    pub fn field(mut self, field: FieldDescription) -> Self {
        self.fields.push(field);
        self
    }

    /// Add a command.
    #[must_use]
    pub fn command(mut self, command: CommandDescription) -> Self {
        self.commands.push(command);
        self
    }

    /// The field called `name`.
    #[must_use]
    pub fn find_field(&self, name: &str) -> Option<&FieldDescription> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The command called `name`.
    #[must_use]
    pub fn find_command(&self, name: &str) -> Option<&CommandDescription> {
        self.commands.iter().find(|c| c.name == name)
    }
}
