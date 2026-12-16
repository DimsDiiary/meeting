use domain::Meeting;

/// Input DTO for creating a meeting via [`crate::CreateMeetingUseCase`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateMeetingInput {
    pub id: String,
    pub title: String,
    pub scheduled_at: String,
    pub participants: Vec<String>,
}

/// Input DTO for adding a participant to an existing meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddParticipantInput {
    pub meeting_id: String,
    pub participant: String,
}

/// Input DTO for rescheduling an existing meeting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RescheduleMeetingInput {
    pub meeting_id: String,
    pub new_time: String,
}

/// Output DTO returned by meeting use cases to outer layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeetingOutput {
    pub id: String,
    pub title: String,
    pub scheduled_at: String,
    pub participants: Vec<String>,
}

impl From<&Meeting> for MeetingOutput {
    fn from(meeting: &Meeting) -> Self {
        Self {
            id: meeting.id().as_str().to_string(),
            title: meeting.title().to_string(),
            scheduled_at: meeting.scheduled_at().to_string(),
            participants: meeting.participants().to_vec(),
        }
    }
}
