use std::fmt;

/// Errors raised by domain invariants or repository contracts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// A required string field was empty or whitespace-only.
    EmptyField(&'static str),
    /// A duplicate participant was added to a meeting.
    DuplicateParticipant(String),
    /// A requested meeting could not be found.
    NotFound(String),
    /// Underlying persistence failure.
    Repository(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "{field} must not be empty"),
            Self::DuplicateParticipant(name) => {
                write!(f, "participant '{name}' is already in the meeting")
            }
            Self::NotFound(id) => write!(f, "meeting '{id}' was not found"),
            Self::Repository(msg) => write!(f, "repository error: {msg}"),
        }
    }
}

impl std::error::Error for DomainError {}
