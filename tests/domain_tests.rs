use domain::{DomainError, Meeting, MeetingId};

#[test]
fn creates_valid_meeting_and_adds_participants() {
    let id = MeetingId::new("mtg-1").expect("valid id");
    let mut meeting =
        Meeting::new(id, "Architecture Sync", "2026-12-16T12:00:00Z").expect("valid meeting");

    meeting.add_participant("Alice").expect("adds Alice");
    meeting.add_participant("Bob").expect("adds Bob");

    assert_eq!(meeting.participants(), &["Alice", "Bob"]);
}

#[test]
fn rejects_empty_title_and_duplicate_participant() {
    let id = MeetingId::new("mtg-2").expect("valid id");
    assert_eq!(
        Meeting::new(id.clone(), "   ", "2026-12-16T12:00:00Z"),
        Err(DomainError::EmptyField("title"))
    );

    let mut meeting = Meeting::new(id, "Standup", "2026-12-16T12:00:00Z").expect("valid meeting");
    meeting.add_participant("Alice").expect("first add");
    assert_eq!(
        meeting.add_participant("Alice"),
        Err(DomainError::DuplicateParticipant("Alice".into()))
    );
}

#[test]
fn validates_and_trims_meeting_id_and_fields() {
    assert_eq!(
        MeetingId::new("   "),
        Err(DomainError::EmptyField("meeting id"))
    );

    let id = MeetingId::new("  mtg-3  ").expect("valid trimmed id");
    assert_eq!(id.as_str(), "mtg-3");

    assert_eq!(
        Meeting::new(id.clone(), "Sync", "  "),
        Err(DomainError::EmptyField("scheduled_at"))
    );

    let mut meeting = Meeting::new(id, "  Sync  ", "  2026-12-16T15:00:00Z  ")
        .expect("valid trimmed meeting");
    assert_eq!(meeting.title(), "Sync");
    assert_eq!(meeting.scheduled_at(), "2026-12-16T15:00:00Z");
    assert_eq!(
        meeting.add_participant("   "),
        Err(DomainError::EmptyField("participant"))
    );
}

#[test]
fn reschedules_meeting_and_rejects_empty_time() {
    let id = MeetingId::new("mtg-4").expect("valid id");
    let mut meeting =
        Meeting::new(id, "Retrospective", "2026-12-16T16:00:00Z").expect("valid meeting");

    meeting
        .reschedule("  2026-12-17T10:30:00Z  ")
        .expect("reschedules meeting");
    assert_eq!(meeting.scheduled_at(), "2026-12-17T10:30:00Z");

    assert_eq!(
        meeting.reschedule(" "),
        Err(DomainError::EmptyField("scheduled_at"))
    );
    assert_eq!(meeting.scheduled_at(), "2026-12-17T10:30:00Z");
}
