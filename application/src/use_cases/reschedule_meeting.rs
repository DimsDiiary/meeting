use std::sync::Arc;

use domain::MeetingRepository;

use crate::dto::meeting_dto::{MeetingOutput, RescheduleMeetingInput};
use crate::errors::ApplicationError;
use crate::use_cases::load_meeting;

/// Use case that updates the scheduled time of an existing meeting.
pub struct RescheduleMeetingUseCase {
    repository: Arc<dyn MeetingRepository + Send + Sync>,
}

impl RescheduleMeetingUseCase {
    /// Creates a new use-case instance backed by a [`MeetingRepository`].
    pub fn new(repository: Arc<dyn MeetingRepository + Send + Sync>) -> Self {
        Self { repository }
    }

    /// Executes the reschedule-meeting workflow.
    pub fn execute(
        &self,
        input: RescheduleMeetingInput,
    ) -> Result<MeetingOutput, ApplicationError> {
        let mut meeting = load_meeting(self.repository.as_ref(), &input.meeting_id)?;
        meeting.reschedule(input.new_time)?;
        self.repository.save(&meeting)?;
        Ok(MeetingOutput::from(&meeting))
    }
}
