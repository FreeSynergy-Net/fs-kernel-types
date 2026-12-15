//! Two sorts' rules for the tests of `field_states`: a person-like one (sensitive fields) and a permit-like one
//! (only narrows). Pattern: Strategy (test doubles of the sorts' rules).
#![allow(dead_code)]

use fs_kernel_types::{
    BaseKinds, CheckedName, FieldStateProblem, KindName, PartName, PublishedKinds, Sensitivity,
    TemplateRule,
};

pub fn part(name: &str) -> PartName {
    PartName::parse(name).unwrap()
}

/// Person-like: the field `phone` is sensitive; any own value is admitted.
pub struct PersonLike;

impl TemplateRule<String> for PersonLike {
    fn admits_template(
        &self,
        child: &KindName,
        template: &KindName,
        kinds: &dyn PublishedKinds,
    ) -> Result<(), FieldStateProblem> {
        // The direct parent kind only.
        let direct = kinds
            .kind(child)
            .is_some_and(|d| d.parents().contains(template));
        direct
            .then_some(())
            .ok_or_else(|| FieldStateProblem::TemplateRefused {
                child: child.clone(),
                template: template.clone(),
            })
    }

    fn admits_own(
        &self,
        _: &PartName,
        _: &String,
        _: Option<&String>,
    ) -> Result<(), FieldStateProblem> {
        Ok(())
    }

    fn sensitivity(&self, field: &PartName) -> Sensitivity {
        if field.as_str() == "phone" {
            Sensitivity::Sensitive
        } else {
            Sensitivity::Open
        }
    }
}

/// Permit-like: a value is a number; an own value may not be wider (greater) than the template's; with no template
/// nothing is allowed (permit Empty allows nothing).
pub struct PermitLike;

impl TemplateRule<u32> for PermitLike {
    fn admits_template(
        &self,
        _: &KindName,
        _: &KindName,
        _: &dyn PublishedKinds,
    ) -> Result<(), FieldStateProblem> {
        Ok(())
    }

    fn admits_own(
        &self,
        field: &PartName,
        own: &u32,
        template: Option<&u32>,
    ) -> Result<(), FieldStateProblem> {
        match template {
            Some(t) if own <= t => Ok(()),
            _ => Err(FieldStateProblem::WiderThanTemplate(field.clone())),
        }
    }

    fn sensitivity(&self, _: &PartName) -> Sensitivity {
        Sensitivity::Open
    }
}

pub fn kinds() -> impl PublishedKinds {
    BaseKinds
}
