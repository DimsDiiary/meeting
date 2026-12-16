use std::sync::{Arc, Mutex};

use application::{
    AddParticipantInput, AddParticipantUseCase, ApplicationError, CreateMeetingInput,
    CreateMeetingUseCase, ListMeetingsUseCase, MeetingOutput, RescheduleMeetingInput,
    RescheduleMeetingUseCase,
};
use domain::{DomainError, Meeting, MeetingId, MeetingRepository};

#[derive(Default)]
struct StubRepo {
    saved: Mutex<Vec<Meeting>>,
}

impl MeetingRepository for StubRepo {
    fn save(&self, meeting: &Meeting) -> Result<(), DomainError> {
        let mut guard = self
            .saved
            .lock()
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        if let Some(existing) = guard.iter_mut().find(|m| m.id() == meeting.id()) {
            *existing = meeting.clone();
        } else {
            guard.push(meeting.clone());
        }
        Ok(())
    }

    fn find_by_id(&self, id: &MeetingId) -> Result<Option<Meeting>, DomainError> {
        let guard = self
            .saved
            .lock()
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(guard.iter().find(|m| m.id() == id).cloned())
    }

    fn list_all(&self) -> Result<Vec<Meeting>, DomainError> {
        let guard = self
            .saved
            .lock()
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(guard.clone())
    }
}

struct FailingRepo;

impl MeetingRepository for FailingRepo {
    fn save(&self, _meeting: &Meeting) -> Result<(), DomainError> {
        Err(DomainError::Repository("disk full".into()))
    }

    fn find_by_id(&self, _id: &MeetingId) -> Result<Option<Meeting>, DomainError> {
        Ok(None)
    }

    fn list_all(&self) -> Result<Vec<Meeting>, DomainError> {
        Ok(Vec::new())
    }
}

#[test]
fn creates_and_persists_meeting() {
    let repo = Arc::new(StubRepo::default());
    let use_case = CreateMeetingUseCase::new(repo.clone());

    let output = use_case
        .execute(CreateMeetingInput {
            id: "mtg-10".into(),
            title: "Sprint Planning".into(),
            scheduled_at: "2026-12-17T09:00:00Z".into(),
            participants: vec!["Alice".into(), "Bob".into()],
        })
        .expect("should succeed");

    assert_eq!(output.id, "mtg-10");
    assert_eq!(output.participants, vec!["Alice", "Bob"]);
    assert_eq!(repo.list_all().expect("list").len(), 1);
}

#[test]
fn does_not_persist_when_validation_fails() {
    let repo = Arc::new(StubRepo::default());
    let use_case = CreateMeetingUseCase::new(repo.clone());

    let result = use_case.execute(CreateMeetingInput {
        id: "mtg-11".into(),
        title: "Planning".into(),
        scheduled_at: "2026-12-17T09:00:00Z".into(),
        participants: vec!["Alice".into(), "Alice".into()],
    });

    assert_eq!(
        result,
        Err(ApplicationError::Domain(DomainError::DuplicateParticipant(
            "Alice".into()
        )))
    );
    assert!(repo.list_all().expect("list").is_empty());
}

#[test]
fn propagates_repository_errors() {
    let use_case = CreateMeetingUseCase::new(Arc::new(FailingRepo));

    let result = use_case.execute(CreateMeetingInput {
        id: "mtg-12".into(),
        title: "Sync".into(),
        scheduled_at: "2026-12-17T11:00:00Z".into(),
        participants: Vec::new(),
    });

    assert_eq!(
        result,
        Err(ApplicationError::Domain(DomainError::Repository(
            "disk full".into()
        )))
    );
}

#[test]
fn lists_empty_repository() {
    let repo = Arc::new(StubRepo::default());
    let use_case = ListMeetingsUseCase::new(repo);

    assert_eq!(use_case.execute().expect("should succeed"), Vec::new());
}

#[test]
fn maps_all_meetings_to_outputs() {
    let repo = Arc::new(StubRepo::default());
    let mut meeting = Meeting::new(
        MeetingId::new("mtg-1").expect("valid id"),
        "Standup",
        "2026-12-16T09:00:00Z",
    )
    .expect("valid meeting");
    meeting.add_participant("Alice").expect("adds Alice");
    repo.save(&meeting).expect("saves meeting");

    let use_case = ListMeetingsUseCase::new(repo);
    let output = use_case.execute().expect("should succeed");

    assert_eq!(
        output,
        vec![MeetingOutput {
            id: "mtg-1".into(),
            title: "Standup".into(),
            scheduled_at: "2026-12-16T09:00:00Z".into(),
            participants: vec!["Alice".into()],
        }]
    );
}

#[test]
fn adds_participant_to_existing_meeting_and_rejects_missing_meeting() {
    let repo = Arc::new(StubRepo::default());
    let create = CreateMeetingUseCase::new(repo.clone());
    let add_participant = AddParticipantUseCase::new(repo.clone());

    create
        .execute(CreateMeetingInput {
            id: "mtg-20".into(),
            title: "Architecture Review".into(),
            scheduled_at: "2026-12-18T10:00:00Z".into(),
            participants: vec!["Alice".into()],
        })
        .expect("creates meeting");

    let updated = add_participant
        .execute(AddParticipantInput {
            meeting_id: "mtg-20".into(),
            participant: "Charlie".into(),
        })
        .expect("adds participant");
    assert_eq!(updated.participants, vec!["Alice", "Charlie"]);

    let missing = add_participant.execute(AddParticipantInput {
        meeting_id: "mtg-missing".into(),
        participant: "Alice".into(),
    });
    assert_eq!(
        missing,
        Err(ApplicationError::Domain(DomainError::NotFound(
            "mtg-missing".into()
        )))
    );
}

#[test]
fn reschedules_existing_meeting_and_rejects_empty_time() {
    let repo = Arc::new(StubRepo::default());
    let create = CreateMeetingUseCase::new(repo.clone());
    let reschedule = RescheduleMeetingUseCase::new(repo);

    create
        .execute(CreateMeetingInput {
            id: "mtg-21".into(),
            title: "Demo".into(),
            scheduled_at: "2026-12-18T13:00:00Z".into(),
            participants: Vec::new(),
        })
        .expect("creates meeting");

    let updated = reschedule
        .execute(RescheduleMeetingInput {
            meeting_id: "mtg-21".into(),
            new_time: "2026-12-19T14:30:00Z".into(),
        })
        .expect("reschedules meeting");
    assert_eq!(updated.scheduled_at, "2026-12-19T14:30:00Z");

    let invalid = reschedule.execute(RescheduleMeetingInput {
        meeting_id: "mtg-21".into(),
        new_time: "  ".into(),
    });
    assert_eq!(
        invalid,
        Err(ApplicationError::Domain(DomainError::EmptyField(
            "scheduled_at"
        )))
    );
}
