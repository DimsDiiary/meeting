use std::sync::Arc;

use domain::MeetingRepository;

use crate::dto::meeting_dto::MeetingOutput;
use crate::errors::ApplicationError;

/// Use case that retrieves all scheduled meetings.
pub struct ListMeetingsUseCase {
    repository: Arc<dyn MeetingRepository + Send + Sync>,
}

impl ListMeetingsUseCase {
    /// Creates a new use-case instance backed by a [`MeetingRepository`].
    pub fn new(repository: Arc<dyn MeetingRepository + Send + Sync>) -> Self {
        Self { repository }
    }

    /// Executes the list-meetings workflow.
    pub fn execute(&self) -> Result<Vec<MeetingOutput>, ApplicationError> {
        let meetings = self.repository.list_all()?;
        Ok(meetings.iter().map(MeetingOutput::from).collect())
    }
}
