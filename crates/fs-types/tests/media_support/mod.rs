//! Helpers of the media tests.
//!
//! Pattern: Builder (test data) – names, media and surroundings made in one line.
#![allow(dead_code)]

use fs_kernel_types::{
    Chain, CommonSets, Depiction, LanguageChain, MediaRef, Medium, ObjectName, Surroundings,
};

pub fn medium(text: &str) -> Medium {
    Medium::parse(text).unwrap()
}

pub fn name(text: &str) -> ObjectName {
    ObjectName::parse(text).unwrap()
}

pub fn media(text: &str) -> MediaRef {
    MediaRef::new(name(text))
}

pub fn wanting(media: &[&str]) -> Surroundings {
    let chain = Chain::new(media.iter().map(|m| medium(m)).collect());
    Surroundings::new(LanguageChain::new(vec![]), CommonSets::default()).with_media(chain)
}

pub fn chair() -> Depiction {
    Depiction::new(
        name("shop.chair"),
        vec![
            (medium("picture-2d"), media("shop.chair-poster")),
            (medium("video"), media("shop.chair-clip")),
        ],
    )
    .unwrap()
}
