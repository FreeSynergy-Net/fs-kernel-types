//! `SecretId`: shows only the id, orders and hashes like the id, never carries a value.

use fs_kernel_types::{ObjectId, Secret, SecretId};

#[test]
fn display_and_debug_print_only_the_id() {
    let id = SecretId::new(ObjectId([
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ]));
    assert_eq!(id.to_string(), "01020304-0506-0708-090a-0b0c0d0e0f10");
    assert_eq!(
        format!("{id:?}"),
        "SecretId(01020304-0506-0708-090a-0b0c0d0e0f10)"
    );
    assert_eq!(format!("{id:#?}"), format!("{id:?}"));
}

#[test]
fn it_is_a_plain_value_next_to_secret() {
    let a = SecretId::from(ObjectId([1; 16]));
    let b = SecretId::new(ObjectId([2; 16]));
    assert!(a < b);
    assert_eq!(a, a.object_id().into());
    let copy = a;
    assert_eq!(copy, a);
    // the value lives in a Secret, the reference does not touch it
    let value = Secret::new(String::from("canary-value"));
    let line = format!("{a} {a:?}");
    assert!(!line.contains(value.expose_secret()));
}
