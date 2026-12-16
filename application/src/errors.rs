use std::fmt;

use domain::DomainError;

/// Errors raised during use-case execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplicationError {
    /// Propagated domain rule or persistence failure.
    Domain(DomainError),
}

impl From<DomainError> for ApplicationError {
    fn from(err: DomainError) -> Self {
        Self::Domain(err)
    }
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for ApplicationError {}
