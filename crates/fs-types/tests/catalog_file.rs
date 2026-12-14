//! T11 of the cut `module-kit`: the catalog file comes back the same, and the same registry is the same bytes.

use fs_kernel_types::{BasicType, FieldDescription, TypeDescription, TypeRegistry};

fn person() -> TypeDescription {
    TypeDescription::new("Person", "fs-people", "RFC 9553 Card", "person").field(
        FieldDescription::new("name", BasicType::Name)
            .required()
            .label("person.name"),
    )
}

fn place() -> TypeDescription {
    TypeDescription::new("Place", "fs-maps", "RFC 5870", "place")
}

fn registry(types: [TypeDescription; 2]) -> TypeRegistry {
    let mut registry = TypeRegistry::new();
    for one in types {
        registry.add(one).expect("sound");
    }
    registry
}

#[test]
fn t11_the_file_comes_back_the_same() {
    let written = registry([person(), place()]);
    let back = TypeRegistry::from_catalog_file(&written.catalog_file()).expect("reads");
    assert_eq!(
        back.iter().collect::<Vec<_>>(),
        written.iter().collect::<Vec<_>>()
    );
    assert_eq!(back.catalog_file(), written.catalog_file());
    let empty = TypeRegistry::from_catalog_file(&TypeRegistry::new().catalog_file());
    assert!(empty.expect("reads").is_empty());
}

#[test]
fn t11_the_same_registry_is_the_same_bytes() {
    let one = registry([person(), place()]).catalog_file();
    assert_eq!(one, registry([place(), person()]).catalog_file());
    let mut other = TypeRegistry::new();
    other.add(person()).expect("sound");
    assert_ne!(one, other.catalog_file());
}

#[test]
fn a_damaged_file_is_an_error() {
    let bytes = registry([person(), place()]).catalog_file();
    for damaged in [&[][..], &bytes[..4], &bytes[..bytes.len() - 8], &[0xff; 16]] {
        assert!(TypeRegistry::from_catalog_file(damaged).is_err());
    }
}

#[test]
fn bytes_after_the_message_are_an_error() {
    let bytes = registry([person(), place()]).catalog_file();
    let junk = [&bytes[..], &[0xff; 3][..]].concat();
    assert!(
        TypeRegistry::from_catalog_file(&junk).is_err(),
        "appended junk"
    );
    let twice = [&bytes[..], &bytes[..]].concat();
    assert!(
        TypeRegistry::from_catalog_file(&twice).is_err(),
        "two messages"
    );
}
