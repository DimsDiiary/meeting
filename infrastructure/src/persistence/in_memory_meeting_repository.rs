use std::collections::HashMap;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use domain::{DomainError, Meeting, MeetingId, MeetingRepository};

/// Thread-safe in-memory implementation of [`MeetingRepository`].
#[derive(Debug, Default)]
pub struct InMemoryMeetingRepository {
    store: RwLock<HashMap<MeetingId, Meeting>>,
}

impl InMemoryMeetingRepository {
    /// Creates an empty [`InMemoryMeetingRepository`].
    pub fn new() -> Self {
        Self::default()
    }

    fn read_store(&self) -> Result<RwLockReadGuard<'_, HashMap<MeetingId, Meeting>>, DomainError> {
        self.store
            .read()
            .map_err(|e| DomainError::Repository(format!("read lock poisoned: {e}")))
    }

    fn write_store(&self) -> Result<RwLockWriteGuard<'_, HashMap<MeetingId, Meeting>>, DomainError> {
        self.store
            .write()
            .map_err(|e| DomainError::Repository(format!("write lock poisoned: {e}")))
    }
}

impl MeetingRepository for InMemoryMeetingRepository {
    fn save(&self, meeting: &Meeting) -> Result<(), DomainError> {
        let mut guard = self.write_store()?;
        guard.insert(meeting.id().clone(), meeting.clone());
        Ok(())
    }

    fn find_by_id(&self, id: &MeetingId) -> Result<Option<Meeting>, DomainError> {
        let guard = self.read_store()?;
        Ok(guard.get(id).cloned())
    }

    fn list_all(&self) -> Result<Vec<Meeting>, DomainError> {
        let guard = self.read_store()?;
        let mut meetings: Vec<Meeting> = guard.values().cloned().collect();
        meetings.sort_by(|a, b| a.id().as_str().cmp(b.id().as_str()));
        Ok(meetings)
    }
}
