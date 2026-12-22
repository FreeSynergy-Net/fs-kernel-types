//! `ImportOrigin`: where an imported object came from (moved down from fs-jscalendar, one definition, §7a.8).
//!
//! Pattern: Value Object composing [`Provenance`] - an import IS a provenance with import facts (the foreign key, the importer, the
//! revision at import); the place (the old `source`) lives in the [`Provenance`], and the finer [`OriginChannel`] maps onto the coarse
//! [`Origin`] in ONE place ([`OriginChannel::origin`]), so nobody keeps the two in step by hand. Fields are private (§7a.7); the optional
//! ones are set with the `with_*` methods.

use crate::{FileRef, LocalDateTime, MediaType, Origin, Provenance, Reference, Revision, Utc};

/// The channel an object came in through (finer than [`Origin`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OriginChannel {
    /// A file.
    File,
    /// A `CalDAV` account.
    CalDav,
    /// A Google account (closed format: import only).
    Google,
    /// A Microsoft account (closed format: import only).
    Outlook,
    /// An iTIP message.
    Itip,
    /// The hub.
    Hub,
    /// A feed by URL (`webcal:`/`https:`): the place is the feed IRI, not a file hash, so repeated fetches share one source.
    Subscription,
}

impl OriginChannel {
    /// The coarse origin of this channel: a file is [`Origin::File`], every account, message, hub and feed is [`Origin::Connection`].
    /// The ONE place the two are kept in step.
    #[must_use]
    pub fn origin(self) -> Origin {
        match self {
            Self::File => Origin::File,
            Self::CalDav
            | Self::Google
            | Self::Outlook
            | Self::Itip
            | Self::Hub
            | Self::Subscription => Origin::Connection,
        }
    }
}

/// The origin of an imported object: a [`Provenance`] plus the facts of the import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportOrigin {
    channel: OriginChannel,
    provenance: Provenance,
    media_type: MediaType,
    foreign_uid: String,
    foreign_recurrence_id: Option<LocalDateTime>,
    foreign_etag: Option<String>,
    prod_id: Option<String>,
    imported: Utc,
    importer: String,
    rev_at_import: Revision,
    original: Option<FileRef>,
}

impl ImportOrigin {
    /// An import origin with the facts every import knows. `place` is the IRI of the collection (accounts), `urn:sha256:<hex>` of the file
    /// (files) or the feed IRI; the optional facts start empty.
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::similar_names)] // the facts every import knows, field for field the old struct
    pub fn new(
        channel: OriginChannel,
        place: Reference,
        media_type: MediaType,
        foreign_uid: impl Into<String>,
        imported: Utc,
        importer: impl Into<String>,
        rev_at_import: Revision,
    ) -> Self {
        Self {
            channel,
            provenance: Provenance::at(channel.origin(), place),
            media_type,
            foreign_uid: foreign_uid.into(),
            foreign_recurrence_id: None,
            foreign_etag: None,
            prod_id: None,
            imported,
            importer: importer.into(),
            rev_at_import,
            original: None,
        }
    }

    /// The foreign `RECURRENCE-ID`, when the object was one occurrence.
    #[must_use]
    pub fn with_foreign_recurrence_id(mut self, id: LocalDateTime) -> Self {
        self.foreign_recurrence_id = Some(id);
        self
    }

    /// The foreign `ETag`.
    #[must_use]
    pub fn with_foreign_etag(mut self, etag: impl Into<String>) -> Self {
        self.foreign_etag = Some(etag.into());
        self
    }

    /// The foreign `PRODID`.
    #[must_use]
    pub fn with_prod_id(mut self, prod_id: impl Into<String>) -> Self {
        self.prod_id = Some(prod_id.into());
        self
    }

    /// The original (place and checksum) when kept: the basis of "byte for byte" round trips (ADR 0085 section 1, ADR 0086 point 4).
    #[must_use]
    pub fn with_original(mut self, original: FileRef) -> Self {
        self.original = Some(original);
        self
    }

    /// How it came in.
    #[must_use]
    pub fn channel(&self) -> OriginChannel {
        self.channel
    }

    /// Where it came from (the coarse origin and the place).
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }

    /// The media type of what was read.
    #[must_use]
    pub fn media_type(&self) -> &MediaType {
        &self.media_type
    }

    /// The foreign `UID`.
    #[must_use]
    pub fn foreign_uid(&self) -> &str {
        &self.foreign_uid
    }

    /// The foreign `RECURRENCE-ID`, when it was one occurrence.
    #[must_use]
    pub fn foreign_recurrence_id(&self) -> Option<&LocalDateTime> {
        self.foreign_recurrence_id.as_ref()
    }

    /// The foreign `ETag`.
    #[must_use]
    pub fn foreign_etag(&self) -> Option<&str> {
        self.foreign_etag.as_deref()
    }

    /// The foreign `PRODID`.
    #[must_use]
    pub fn prod_id(&self) -> Option<&str> {
        self.prod_id.as_deref()
    }

    /// When it was imported.
    #[must_use]
    pub fn imported(&self) -> Utc {
        self.imported
    }

    /// Name and version of the importer.
    #[must_use]
    pub fn importer(&self) -> &str {
        &self.importer
    }

    /// The revision of the row at import. "Unchanged since import" is computed from it, the file name never counts (ADR 0085 section 1).
    #[must_use]
    pub fn rev_at_import(&self) -> Revision {
        self.rev_at_import
    }

    /// The original, when kept.
    #[must_use]
    pub fn original(&self) -> Option<&FileRef> {
        self.original.as_ref()
    }
}
