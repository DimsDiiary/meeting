use std::sync::Arc;

use domain::{Meeting, MeetingId, MeetingRepository};

use crate::dto::meeting_dto::{CreateMeetingInput, MeetingOutput};
use crate::errors::ApplicationError;

/// Use case that validates, constructs, and persists a new [`Meeting`].
pub struct CreateMeetingUseCase {
    repository: Arc<dyn MeetingRepository + Send + Sync>,
}

impl CreateMeetingUseCase {
    /// Creates a new use-case instance backed by a [`MeetingRepository`].
    pub fn new(repository: Arc<dyn MeetingRepository + Send + Sync>) -> Self {
        Self { repository }
    }

    /// Executes the create-meeting workflow.
    pub fn execute(&self, input: CreateMeetingInput) -> Result<MeetingOutput, ApplicationError> {
        let id = MeetingId::new(input.id)?;
        let mut meeting = Meeting::new(id, input.title, input.scheduled_at)?;

        for participant in input.participants {
            meeting.add_participant(participant)?;
        }

        self.repository.save(&meeting)?;
        Ok(MeetingOutput::from(&meeting))
    }
}
