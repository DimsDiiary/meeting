use application::{
    AddParticipantInput, ApplicationError, CreateMeetingInput, MeetingOutput,
    RescheduleMeetingInput,
};

use crate::di::container::AppContainer;

/// Presentation-layer controller translating requests into use-case calls.
pub struct MeetingController {
    container: AppContainer,
}

impl MeetingController {
    /// Creates a new [`MeetingController`] backed by an [`AppContainer`].
    pub fn new(container: AppContainer) -> Self {
        Self { container }
    }

    /// Handles a request to schedule a meeting.
    pub fn schedule(
        &self,
        id: &str,
        title: &str,
        scheduled_at: &str,
        participants: Vec<String>,
    ) -> Result<MeetingOutput, ApplicationError> {
        self.container.create_meeting.execute(CreateMeetingInput {
            id: id.to_string(),
            title: title.to_string(),
            scheduled_at: scheduled_at.to_string(),
            participants,
        })
    }

    /// Handles a request to list all scheduled meetings.
    pub fn list(&self) -> Result<Vec<MeetingOutput>, ApplicationError> {
        self.container.list_meetings.execute()
    }

    /// Handles a request to add a participant to an existing meeting.
    pub fn add_participant(
        &self,
        meeting_id: &str,
        participant: &str,
    ) -> Result<MeetingOutput, ApplicationError> {
        self.container.add_participant.execute(AddParticipantInput {
            meeting_id: meeting_id.to_string(),
            participant: participant.to_string(),
        })
    }

    /// Handles a request to reschedule an existing meeting.
    pub fn reschedule(
        &self,
        meeting_id: &str,
        new_time: &str,
    ) -> Result<MeetingOutput, ApplicationError> {
        self.container
            .reschedule_meeting
            .execute(RescheduleMeetingInput {
                meeting_id: meeting_id.to_string(),
                new_time: new_time.to_string(),
            })
    }
}
