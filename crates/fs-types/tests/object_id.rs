//! The one `ObjectId`: `UUIDv7` only by construction, and the stored form of `uuid::Uuid`.

use fs_types::{ObjectId, TypeProblem};

const V7: &str = "0190f2c0-7b1e-7abc-8def-0123456789ab";
const V4: &str = "0190f2c0-7b1e-4abc-8def-0123456789ab";

#[test]
fn only_version_7_is_made() {
    let uuid = uuid::Uuid::try_parse(V7).unwrap();
    let id = ObjectId::from_uuid(uuid).unwrap();
    assert_eq!(id.as_uuid(), uuid);
    assert_eq!(id.0, *uuid.as_bytes());
    let v4 = uuid::Uuid::try_parse(V4).unwrap();
    assert_eq!(ObjectId::from_uuid(v4), Err(TypeProblem::BadId));
    assert_eq!(V4.parse::<ObjectId>(), Err(TypeProblem::BadId));
    assert_eq!("x".parse::<ObjectId>(), Err(TypeProblem::BadId));
}

#[test]
fn text_is_hyphenated_lower_case_and_urn_is_read() {
    let id: ObjectId = format!("urn:uuid:{}", V7.to_uppercase()).parse().unwrap();
    assert_eq!(id.to_string(), V7);
}

#[cfg(feature = "serde")]
#[test]
fn stored_form_is_that_of_uuid() {
    let id: ObjectId = V7.parse().unwrap();
    let json = serde_json::to_string(&id).unwrap();
    assert_eq!(json, serde_json::to_string(&id.as_uuid()).unwrap());
    assert_eq!(json, format!("\"{V7}\""));
    assert_eq!(serde_json::from_str::<ObjectId>(&json).unwrap(), id);
    // A stored id of another version stays readable.
    let old: ObjectId = serde_json::from_str(&format!("\"{V4}\"")).unwrap();
    assert_eq!(old.to_string(), V4);
}

#[cfg(feature = "v7")]
#[test]
fn a_new_id_is_version_7() {
    assert_eq!(ObjectId::new().as_uuid().get_version_num(), 7);
    assert_ne!(ObjectId::default(), ObjectId::default());
}
