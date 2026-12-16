pub mod add_participant;
pub mod create_meeting;
pub mod list_meetings;
pub mod reschedule_meeting;

use domain::{DomainError, Meeting, MeetingId, MeetingRepository};

use crate::errors::ApplicationError;

pub(crate) fn load_meeting(
    repository: &dyn MeetingRepository,
    raw_id: &str,
) -> Result<Meeting, ApplicationError> {
    let id = MeetingId::new(raw_id)?;
    let meeting = repository
        .find_by_id(&id)?
        .ok_or_else(|| DomainError::NotFound(id.as_str().to_string()))?;
    Ok(meeting)
}
