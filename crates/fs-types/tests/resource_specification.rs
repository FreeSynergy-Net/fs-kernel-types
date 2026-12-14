//! The base kind `ResourceSpecification` and `SpecificationRef` (TP-1, review T2 and T5): the rows S1 to S3.
//!
//! Pattern: Specification (tests of `BaseKinds`, `TypeRegistry::resolve` and the typed reference over the base kind).
mod inherit_support;

use fs_kernel_types::kit::RESOURCE_SPECIFICATION;
use fs_kernel_types::{
    BaseKinds, BasicType, BasicValue, KindName, PublishedKinds, Reference, SpecificationProblem,
    SpecificationRef, TypeDescription, TypeRegistry,
};

use inherit_support::*;

/// S1: the base extends `Object`, lists its fields first, and has the own fields of the kit, `name` required.
#[test]
fn s1_the_base_extends_object_and_has_the_own_fields_of_the_kit() {
    let base = BaseKinds
        .kind(&KindName::resource_specification())
        .unwrap();
    base.validate().unwrap();
    assert_eq!(base.parents(), [KindName::object()]);
    assert_eq!(base.commands, vec![]);
    let all: Vec<&str> = base.fields.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(
        all,
        [
            "id",
            "published",
            "updated",
            "name",
            "description",
            "defaultUnit",
            "dimension"
        ]
    );
    let own = &base.fields[3..];
    assert!(own.iter().all(|x| !x.read_only && x.label.contains('.')));
    assert_eq!(own.iter().filter(|x| x.required).count(), 1);
    assert!(own[0].required);
    assert_eq!(own[0].basic, BasicType::Text);
    assert_eq!(own.len(), RESOURCE_SPECIFICATION.fields.len());
}

/// S2: a kind that extends it (Product, then ProductGroup) resolves with the base fields first, nothing doubled.
#[test]
fn s2_product_and_product_group_extend_it_in_a_chain() {
    let r = resolve(vec![
        sheet("Product", vec![f("sku")], &["ResourceSpecification"]),
        sheet("ProductGroup", vec![f("varies")], &["Product"]),
    ])
    .unwrap();
    let group = names(&r, "ProductGroup");
    assert_eq!(group.len(), 9);
    assert_eq!(group[..4], ["id", "published", "updated", "name"]);
    assert_eq!(group[7..], ["sku", "varies"]);
}

struct Kinds(TypeRegistry);

impl PublishedKinds for Kinds {
    fn kind(&self, name: &KindName) -> Option<&TypeDescription> {
        use fs_kernel_types::CheckedName;
        self.0.get(name.as_str()).or_else(|| BaseKinds.kind(name))
    }
}

fn reference() -> Reference {
    Reference::parse("https://example.org/product/1").unwrap()
}

/// S3: a specification reference is made only for a kind that is, or extends, `ResourceSpecification`.
#[test]
fn s3_a_specification_ref_names_a_specification_kind_and_nothing_else() {
    let kinds = Kinds(
        resolve(vec![
            sheet("Product", vec![], &["ResourceSpecification"]),
            sheet("ProductGroup", vec![], &["Product"]),
        ])
        .unwrap(),
    );
    for name in ["ResourceSpecification", "Product", "ProductGroup"] {
        let kind = kind(name);
        let made = SpecificationRef::from_reference(reference(), kind.clone(), &kinds).unwrap();
        assert_eq!((made.kind(), made.target()), (&kind, &reference()));
    }
    let document = SpecificationRef::from_reference(reference(), KindName::document(), &kinds);
    assert_eq!(
        document,
        Err(SpecificationProblem::NotASpecification(KindName::document()))
    );
    let unknown = SpecificationRef::from_reference(reference(), kind("Gadget"), &kinds);
    assert_eq!(
        unknown,
        Err(SpecificationProblem::UnknownKind(kind("Gadget")))
    );
    assert_eq!(
        SpecificationProblem::NotASpecification(kind("X")).code(),
        "specification.not-a-specification"
    );
}

/// S4: the row K9 covers the base: green, and red when the base drops a field of `Object`.
#[cfg(feature = "conformance")]
#[test]
fn s4_the_conformance_row_goes_red_for_a_specification_that_drops_a_field() {
    use fs_kernel_types::kit::inheritance::{InheritRule, run};
    struct Broken(TypeDescription);
    impl PublishedKinds for Broken {
        fn kind(&self, n: &KindName) -> Option<&TypeDescription> {
            if *n == KindName::resource_specification() {
                Some(&self.0)
            } else {
                BaseKinds.kind(n)
            }
        }
    }
    assert_eq!(run(&BaseKinds), vec![]);
    let mut bad = BaseKinds
        .kind(&KindName::resource_specification())
        .unwrap()
        .clone();
    bad.fields.remove(1);
    assert!(
        run(&Broken(bad))
            .iter()
            .any(|x| x.rule == InheritRule::CreativeWorkBase)
    );
}
