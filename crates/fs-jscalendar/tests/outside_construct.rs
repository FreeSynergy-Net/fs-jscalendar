//! Other crates build the `#[non_exhaustive]` values through the constructors (public API only).
//!
//! Pattern: Specification by example.

use fs_jscalendar::alert::{Alert, AlertAction, RelativeTo, Trigger};
use fs_jscalendar::origin::{Origin, OriginChannel};
use fs_jscalendar::recurrence::{Frequency, RecurrenceRule, RuleEnd};
use fs_types::{BasicValue, FileRef, LocalDateTime, MediaType, Reference, Revision, Utc};

fn origin() -> Origin {
    Origin::new(
        OriginChannel::CalDav,
        Reference::parse("https://example.org/cal/").unwrap(),
        MediaType("text/calendar".to_owned()),
        "uid-1",
        Utc::from_millis(1_000),
        "importer 1.0",
        Revision(7),
    )
}

#[test]
fn origin_new_sets_the_required_fields_and_leaves_the_optional_ones_empty() {
    let o = origin();
    assert_eq!(o.channel, OriginChannel::CalDav);
    assert_eq!(o.foreign_uid, "uid-1");
    assert_eq!(o.importer, "importer 1.0");
    assert_eq!(o.rev_at_import, Revision(7));
    assert_eq!(o.imported, Utc::from_millis(1_000));
    assert!(o.foreign_recurrence_id.is_none());
    assert!(o.foreign_etag.is_none());
    assert!(o.prod_id.is_none());
    assert!(o.original.is_none());
}

#[test]
fn origin_optional_fields_can_be_assigned_from_outside() {
    let mut o = origin();
    o.foreign_recurrence_id = Some(LocalDateTime::parse("2026-12-01T09:00:00").unwrap());
    o.foreign_etag = Some("\"abc\"".to_owned());
    o.prod_id = Some("-//x//y//EN".to_owned());
    o.original = None::<FileRef>;
    assert_eq!(o.foreign_etag.as_deref(), Some("\"abc\""));
    assert_eq!(o.prod_id.as_deref(), Some("-//x//y//EN"));
    assert!(o.foreign_recurrence_id.is_some());
    assert_ne!(o, origin());
}

#[test]
fn alert_new_and_acknowledged_assignment() {
    let mut a = Alert::new(
        "a1",
        Trigger::Offset {
            seconds: -60,
            relative_to: RelativeTo::Start,
        },
        AlertAction::Email,
    );
    assert!(a.acknowledged.is_none());
    a.acknowledged = Some(Utc::from_millis(5));
    assert_eq!(a.acknowledged, Some(Utc::from_millis(5)));
}

#[test]
fn recurrence_rule_every_is_plain_and_fields_are_settable() {
    let mut r = RecurrenceRule::every(Frequency::Weekly, 2);
    assert_eq!(r.interval, 2);
    assert_eq!(r.by_day.len(), 0);
    assert_eq!(r.end, RuleEnd::Never);
    r.end = RuleEnd::Count(3);
    assert_eq!(r.end, RuleEnd::Count(3));
}

#[test]
fn model_struct_is_built_from_outside_by_default_and_assignment() {
    use fs_jscalendar::model::Participant;
    let mut p = Participant::default();
    p.name = Some("Ada".to_owned());
    p.email = Some("ada@example.org".to_owned());
    p.roles.insert("attendee".to_owned(), true);
    assert_eq!(p.name.as_deref(), Some("Ada"));

    let q = Participant::person("Bob", "bob@example.org", "owner");
    assert_eq!(
        q.calendar_address.as_deref(),
        Some("mailto:bob@example.org")
    );
    assert_eq!(q.roles.get("owner"), Some(&true));
}
