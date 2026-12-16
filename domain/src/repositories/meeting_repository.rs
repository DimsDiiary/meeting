use crate::entities::meeting::{Meeting, MeetingId};
use crate::errors::DomainError;

/// Output port defining persistence operations for [`Meeting`] aggregates.
pub trait MeetingRepository {
    /// Persists a new or updated meeting.
    fn save(&self, meeting: &Meeting) -> Result<(), DomainError>;

    /// Retrieves a meeting by its identifier, if present.
    fn find_by_id(&self, id: &MeetingId) -> Result<Option<Meeting>, DomainError>;

    /// Lists all persisted meetings.
    fn list_all(&self) -> Result<Vec<Meeting>, DomainError>;
}
