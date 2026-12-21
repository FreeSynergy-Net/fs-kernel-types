//! Pattern: Arrange-Act-Assert (the ONE `MediaType`: the checked door, the same rules the formats crate had).

use fs_kernel_types::MediaType;

#[test]
fn a_media_type_is_folded_and_loses_its_parameters() {
    let t = MediaType::new(" Text/Markdown; charset=utf-8 ").expect("a media type");
    assert_eq!(t.as_str(), "text/markdown");
    assert_eq!((t.kind(), t.subtype()), ("text", "markdown"));
    assert_eq!(t.to_string(), "text/markdown");
}

#[test]
fn what_rfc_6838_does_not_allow_is_refused() {
    for bad in [
        "",
        "text",
        "/x",
        "text/",
        "te xt/x",
        "text/x y",
        "-a/b",
        "a/-b",
        &format!("a/{}", "b".repeat(128)),
    ] {
        assert!(MediaType::new(bad).is_none(), "{bad}");
    }
    assert!(MediaType::new("application/vnd.oasis.opendocument.text").is_some());
}

#[test]
fn a_scheme_is_looked_up_like_a_media_type() {
    assert_eq!(
        MediaType::of_scheme("webcal").unwrap().as_str(),
        "x-scheme-handler/webcal"
    );
    assert!(MediaType::of_scheme("web cal").is_none());
}

#[test]
fn the_older_field_door_still_builds_and_orders() {
    assert!(MediaType("a/b".to_owned()) < MediaType::new("a/c").unwrap());
}
