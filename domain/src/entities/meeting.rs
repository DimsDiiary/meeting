use crate::errors::DomainError;

/// Strongly typed identifier for a [`Meeting`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MeetingId(String);

impl MeetingId {
    /// Creates a validated [`MeetingId`] from a non-empty string.
    pub fn new(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into().trim().to_string();
        if value.is_empty() {
            return Err(DomainError::EmptyField("meeting id"));
        }
        Ok(Self(value))
    }

    /// Returns the underlying string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Core domain entity representing a scheduled meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    id: MeetingId,
    title: String,
    scheduled_at: String,
    participants: Vec<String>,
}

impl Meeting {
    /// Constructs a new [`Meeting`] after enforcing domain invariants.
    pub fn new(
        id: MeetingId,
        title: impl Into<String>,
        scheduled_at: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let title = require_non_empty("title", title)?;
        let scheduled_at = require_non_empty("scheduled_at", scheduled_at)?;

        Ok(Self {
            id,
            title,
            scheduled_at,
            participants: Vec::new(),
        })
    }

    /// Returns the meeting's unique identifier.
    pub fn id(&self) -> &MeetingId {
        &self.id
    }

    /// Returns the meeting's title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the scheduled date/time representation.
    pub fn scheduled_at(&self) -> &str {
        &self.scheduled_at
    }

    /// Returns the list of participants.
    pub fn participants(&self) -> &[String] {
        &self.participants
    }

    /// Adds a non-empty, non-duplicate participant to the meeting.
    pub fn add_participant(&mut self, participant: impl Into<String>) -> Result<(), DomainError> {
        let participant = require_non_empty("participant", participant)?;
        if self.participants.iter().any(|existing| existing == &participant) {
            return Err(DomainError::DuplicateParticipant(participant));
        }
        self.participants.push(participant);
        Ok(())
    }

    /// Reschedules the meeting to a new non-empty timestamp string.
    pub fn reschedule(&mut self, new_time: impl Into<String>) -> Result<(), DomainError> {
        self.scheduled_at = require_non_empty("scheduled_at", new_time)?;
        Ok(())
    }
}

fn require_non_empty(field: &'static str, value: impl Into<String>) -> Result<String, DomainError> {
    let trimmed = value.into().trim().to_string();
    if trimmed.is_empty() {
        return Err(DomainError::EmptyField(field));
    }
    Ok(trimmed)
}
