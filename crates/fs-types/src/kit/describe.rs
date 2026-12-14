//! The runtime description of a kit: the same fields as [`FieldDescription`]s, so the catalog and the storage form come
//! from one list.
//!
//! Pattern: Adapter – `Kit` (const data) to `FieldDescription` (the description every program reports, ADR 0066).

use super::Kit;
use crate::{CheckedName, DimensionName, FieldDescription};

fn lower_camel(snake: &str) -> String {
    let mut out = String::with_capacity(snake.len());
    let mut up = false;
    for c in snake.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.push(c.to_ascii_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

impl Kit {
    /// The fields as descriptions: name in lower camel case, `choices`, `required`, `dimension`.
    ///
    /// # Panics
    /// A kit field names a dimension that is no `DimensionName` (the kits of this crate are tested).
    #[must_use]
    pub fn field_descriptions(&self) -> Vec<FieldDescription> {
        self.fields
            .iter()
            .map(|f| {
                let mut d = FieldDescription::new(&lower_camel(f.name), f.basic);
                d.required = f.required;
                d.read_only = f.read_only;
                f.label.clone_into(&mut d.label);
                d.choices = f.choices.iter().map(|c| (*c).to_owned()).collect();
                d.dimension = (!f.dimension.is_empty()).then(|| {
                    DimensionName::parse(f.dimension).expect("a kit dimension is a valid name")
                });
                d
            })
            .collect()
    }
}
