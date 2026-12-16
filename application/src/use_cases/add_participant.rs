use std::sync::Arc;

use domain::MeetingRepository;

use crate::dto::meeting_dto::{AddParticipantInput, MeetingOutput};
use crate::errors::ApplicationError;
use crate::use_cases::load_meeting;

/// Use case that adds a participant to an existing scheduled meeting.
pub struct AddParticipantUseCase {
    repository: Arc<dyn MeetingRepository + Send + Sync>,
}

impl AddParticipantUseCase {
    /// Creates a new use-case instance backed by a [`MeetingRepository`].
    pub fn new(repository: Arc<dyn MeetingRepository + Send + Sync>) -> Self {
        Self { repository }
    }

    /// Executes the add-participant workflow.
    pub fn execute(&self, input: AddParticipantInput) -> Result<MeetingOutput, ApplicationError> {
        let mut meeting = load_meeting(self.repository.as_ref(), &input.meeting_id)?;
        meeting.add_participant(input.participant)?;
        self.repository.save(&meeting)?;
        Ok(MeetingOutput::from(&meeting))
    }
}
