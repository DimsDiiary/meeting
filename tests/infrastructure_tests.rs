use std::sync::Arc;
use std::thread;

use domain::{Meeting, MeetingId, MeetingRepository};
use infrastructure::InMemoryMeetingRepository;

fn sample_meeting(id: &str, title: &str) -> Meeting {
    Meeting::new(
        MeetingId::new(id).expect("valid id"),
        title,
        "2026-12-16T14:00:00Z",
    )
    .expect("valid meeting")
}

#[test]
fn saves_finds_and_lists_meetings() {
    let repo = InMemoryMeetingRepository::new();
    let meeting = sample_meeting("mtg-1", "Design Review");

    repo.save(&meeting).expect("saves meeting");

    assert_eq!(
        repo.find_by_id(meeting.id()).expect("finds"),
        Some(meeting.clone())
    );
    assert_eq!(repo.list_all().expect("lists"), vec![meeting]);
}

#[test]
fn returns_none_for_missing_meeting_and_empty_when_no_entries() {
    let repo = InMemoryMeetingRepository::new();
    let missing_id = MeetingId::new("mtg-missing").expect("valid id");

    assert_eq!(repo.find_by_id(&missing_id).expect("finds"), None);
    assert_eq!(repo.list_all().expect("lists"), Vec::new());
}

#[test]
fn overwrites_existing_meeting_with_same_id() {
    let repo = InMemoryMeetingRepository::new();
    let initial = sample_meeting("mtg-1", "Initial Title");
    let mut updated = sample_meeting("mtg-1", "Updated Title");
    updated.add_participant("Alice").expect("adds participant");

    repo.save(&initial).expect("saves initial");
    repo.save(&updated).expect("overwrites meeting");

    assert_eq!(
        repo.find_by_id(updated.id()).expect("finds"),
        Some(updated.clone())
    );
    assert_eq!(repo.list_all().expect("lists"), vec![updated]);
}

#[test]
fn lists_meetings_sorted_by_id() {
    let repo = InMemoryMeetingRepository::new();
    let second = sample_meeting("mtg-2", "Second");
    let first = sample_meeting("mtg-1", "First");
    let third = sample_meeting("mtg-3", "Third");

    repo.save(&second).expect("saves second");
    repo.save(&third).expect("saves third");
    repo.save(&first).expect("saves first");

    let ids: Vec<String> = repo
        .list_all()
        .expect("lists")
        .into_iter()
        .map(|m| m.id().as_str().to_string())
        .collect();
    assert_eq!(ids, vec!["mtg-1", "mtg-2", "mtg-3"]);
}

#[test]
fn supports_concurrent_saves_and_reads() {
    let repo = Arc::new(InMemoryMeetingRepository::new());
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let repo = Arc::clone(&repo);
            thread::spawn(move || {
                let meeting = sample_meeting(&format!("mtg-{i}"), &format!("Meeting {i}"));
                repo.save(&meeting).expect("concurrent save");
                repo.find_by_id(meeting.id()).expect("concurrent read")
            })
        })
        .collect();

    for handle in handles {
        assert!(handle.join().expect("thread completes").is_some());
    }
    assert_eq!(repo.list_all().expect("lists").len(), 8);
}
