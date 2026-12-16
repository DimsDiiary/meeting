use application::ApplicationError;
use domain::DomainError;
use presentation::controllers::meeting_controller::MeetingController;
use presentation::di::container::AppContainer;
use presentation::ui::meeting_app::MeetingApp;

#[test]
fn schedules_reschedules_and_adds_participant_end_to_end() {
    let controller = MeetingController::new(AppContainer::build());

    let created = controller
        .schedule(
            "mtg-1",
            "Kickoff Meeting",
            "2026-12-16T12:00:00Z",
            vec!["Alice".into(), "Bob".into()],
        )
        .expect("should schedule meeting");

    assert_eq!(created.id, "mtg-1");
    assert_eq!(created.participants, vec!["Alice", "Bob"]);

    let with_charlie = controller
        .add_participant("mtg-1", "Charlie")
        .expect("should add participant");
    assert_eq!(with_charlie.participants, vec!["Alice", "Bob", "Charlie"]);

    let rescheduled = controller
        .reschedule("mtg-1", "2026-12-17T10:00:00Z")
        .expect("should reschedule");
    assert_eq!(rescheduled.scheduled_at, "2026-12-17T10:00:00Z");

    let meetings = controller.list().expect("should list meetings");
    assert_eq!(meetings, vec![rescheduled]);
}

#[test]
fn rejects_empty_title() {
    let controller = MeetingController::new(AppContainer::build());

    let result = controller.schedule("mtg-2", "   ", "2026-12-16T12:00:00Z", Vec::new());

    assert_eq!(
        result,
        Err(ApplicationError::Domain(DomainError::EmptyField("title")))
    );
    assert_eq!(controller.list().expect("should list"), Vec::new());
}

#[test]
fn meeting_app_initializes_with_seeded_meeting_and_selection() {
    let app = MeetingApp::new(MeetingController::new(AppContainer::build()));

    assert_eq!(app.meetings().len(), 1);
    assert_eq!(app.selected_id(), Some("mtg-1"));
    assert_eq!(app.status(), None);
}
