//! Pattern: Arrange-Act-Assert (an import origin is a provenance with import facts; the channel maps onto the coarse origin in one place).

use fs_kernel_types::{
    BasicValue as _, ImportOrigin, MediaType, Origin, OriginChannel, Reference, Revision, Utc,
};

fn made(channel: OriginChannel, place: &str) -> ImportOrigin {
    ImportOrigin::new(
        channel,
        Reference::parse(place).unwrap(),
        MediaType::new("text/calendar").unwrap(),
        "uid-1@example.org",
        Utc::from_millis(1_794_821_405_123),
        "importer 0.1",
        Revision(7),
    )
}

#[test]
fn a_file_channel_is_the_file_origin_and_every_other_channel_a_connection() {
    for (channel, origin) in [
        (OriginChannel::File, Origin::File),
        (OriginChannel::CalDav, Origin::Connection),
        (OriginChannel::Google, Origin::Connection),
        (OriginChannel::Outlook, Origin::Connection),
        (OriginChannel::Itip, Origin::Connection),
        (OriginChannel::Hub, Origin::Connection),
        (OriginChannel::Subscription, Origin::Connection),
    ] {
        assert_eq!(channel.origin(), origin, "{channel:?}");
        assert_eq!(
            made(channel, "https://cal.example/home")
                .provenance()
                .origin(),
            origin
        );
    }
}

#[test]
fn the_place_is_the_one_of_the_provenance_and_the_facts_read_back() {
    let o = made(OriginChannel::Subscription, "https://feeds.example/a.ics");
    assert_eq!(
        o.provenance().place().unwrap().canonical(),
        "https://feeds.example/a.ics"
    );
    assert_eq!(o.channel(), OriginChannel::Subscription);
    assert_eq!(o.media_type().as_str(), "text/calendar");
    assert_eq!(o.foreign_uid(), "uid-1@example.org");
    assert_eq!(o.importer(), "importer 0.1");
    assert_eq!(o.rev_at_import(), Revision(7));
    assert!(o.foreign_etag().is_none() && o.prod_id().is_none() && o.original().is_none());
}

#[test]
fn the_optional_facts_are_set_by_the_with_methods() {
    let o = made(OriginChannel::CalDav, "https://cal.example/home")
        .with_foreign_etag("\"abc\"")
        .with_prod_id("-//Example//EN");
    assert_eq!(o.foreign_etag(), Some("\"abc\""));
    assert_eq!(o.prod_id(), Some("-//Example//EN"));
}
