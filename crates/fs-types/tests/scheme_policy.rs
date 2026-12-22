//! The scheme policy: the floor holds under every list, the scheme is cut from the raw text, nothing is repaired.

use fs_kernel_types::{NEVER_ALLOWED, SchemeName, SchemePolicy, SchemeProblem};

fn policies() -> Vec<(&'static str, SchemePolicy)> {
    vec![
        ("link", SchemePolicy::link()),
        ("layout", SchemePolicy::layout()),
        ("any_valid", SchemePolicy::any_valid()),
        (
            "lists the floor itself",
            SchemePolicy::listed(["javascript", "data", "file", "blob", "vbscript", "https"])
                .unwrap(),
        ),
    ]
}

#[test]
fn the_floor_is_refused_under_every_policy_whatever_the_case() {
    for (which, p) in policies() {
        for name in NEVER_ALLOWED {
            for text in [
                name.to_owned(),
                name.to_uppercase(),
                format!("{}{}", name[..1].to_uppercase(), &name[1..]),
            ] {
                let address = format!("{text}:x");
                assert!(
                    matches!(p.check_address(&address), Err(SchemeProblem::NotAllowed(_))),
                    "{which}: {address}"
                );
            }
        }
    }
}

#[test]
fn look_alikes_are_refused_never_trimmed_under_every_policy() {
    for address in [
        "java\tscript:x",
        "java\nscript:x",
        "java\rscript:x",
        " javascript:x",
        "\u{0}javascript:x",
        "javascript :x",
        "%6aavascript:x",
        "java%73cript:x",
        "\u{200b}javascript:x",
        "javascript\u{0}:x",
        ":x",
        "no colon",
        "1http://x",
    ] {
        for (which, p) in policies() {
            assert_eq!(
                p.check_address(address),
                Err(SchemeProblem::Bad),
                "{which}: {address:?}"
            );
        }
    }
}

#[test]
fn upper_case_is_one_scheme_with_its_lower_case() {
    let p = SchemePolicy::link();
    assert_eq!(
        p.check_address("HTTPS://example.org").unwrap().as_str(),
        "https"
    );
    assert!(p.allows(&SchemeName::parse("Mailto").unwrap()));
}

#[test]
fn the_default_lists_are_what_the_data_says() {
    let link = SchemePolicy::link();
    for ok in ["http", "https", "mailto", "tel"] {
        assert!(link.allows(&SchemeName::parse(ok).unwrap()), "{ok}");
    }
    for no in ["ssh", "ftp", "ms-msdt"] {
        assert!(!link.allows(&SchemeName::parse(no).unwrap()), "{no}");
    }
    let layout = SchemePolicy::layout();
    for ok in ["https", "http", "ssh"] {
        assert!(layout.allows(&SchemeName::parse(ok).unwrap()), "{ok}");
    }
    assert!(!layout.allows(&SchemeName::parse("mailto").unwrap()));
    assert_eq!(SchemePolicy::shipped("nothing"), None);
}

#[test]
fn listed_validates_and_drops_doubles() {
    assert_eq!(SchemePolicy::listed(["ht tp"]), Err(SchemeProblem::Bad));
    assert_eq!(SchemePolicy::listed([""]), Err(SchemeProblem::Bad));
    assert_eq!(
        SchemePolicy::listed(["HTTPS", "https", "Mailto"]).unwrap(),
        SchemePolicy::listed(["https", "mailto"]).unwrap()
    );
}

#[test]
fn any_valid_takes_other_valid_names_but_never_the_floor() {
    let p = SchemePolicy::any_valid();
    assert!(p.check_address("urn:isbn:1").is_ok());
    assert!(p.check_address("git+ssh://h/x").is_ok());
    assert!(p.check_address("data:text/html,x").is_err());
}
