//! Where an imported object came from (fs-objects `object_origin`), shared by calendar and tasks.
//!
//! Pattern: Value object — plain data, read only. "Unchanged since import" is computed
//! (`revision == rev_at_import`), the file name never counts (ADR 0085 section 1). The shape is
//! field for field the one both topic traits use, so their stand-ins convert without loss.

use fs_types::{FileRef, LocalDateTime, MediaType, Reference, Revision, Utc};

/// The channel an object came in through.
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
    /// A feed by URL (`webcal:`/`https:`): `Origin::source` is the feed IRI, not a file hash, so
    /// repeated fetches share one source. JMAP is deliberately not in v1.
    Subscription,
}

/// The origin of an imported object.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Origin {
    /// How it came in.
    pub channel: OriginChannel,
    /// Accounts: IRI of the collection; files: `urn:sha256:<hex>` of the file; feeds: the feed IRI.
    pub source: Reference,
    /// The media type of what was read.
    pub media_type: MediaType,
    /// The foreign `UID`.
    pub foreign_uid: String,
    /// The foreign `RECURRENCE-ID`, when it was one occurrence.
    pub foreign_recurrence_id: Option<LocalDateTime>,
    /// The foreign `ETag`.
    pub foreign_etag: Option<String>,
    /// The foreign `PRODID`.
    pub prod_id: Option<String>,
    /// When it was imported.
    pub imported: Utc,
    /// Name and version of the importer.
    pub importer: String,
    /// The revision of the row at import.
    pub rev_at_import: Revision,
    /// The original (place and checksum) when kept: the basis of "byte for byte" round trips
    /// (ADR 0085 section 1, ADR 0086 point 4).
    pub original: Option<FileRef>,
}

impl Origin {
    /// An origin with the fields every import knows; `foreign_recurrence_id`, `foreign_etag`, `prod_id` and
    /// `original` start as `None` and are set on the value (the fields stay public). The struct is
    /// `#[non_exhaustive]` (it grows with the standard), so other crates build it through this function.
    ///
    /// Pattern: Factory method (builder-light) - the one way to make the value from outside the crate; the
    /// optional fields are set by plain assignment instead of a builder type.
    #[must_use]
    #[allow(clippy::similar_names)] // the argument names are the field names
    pub fn new(
        channel: OriginChannel,
        source: Reference,
        media_type: MediaType,
        foreign_uid: impl Into<String>,
        imported: Utc,
        importer: impl Into<String>,
        rev_at_import: Revision,
    ) -> Self {
        Self {
            channel,
            source,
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
}
