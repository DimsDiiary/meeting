use std::sync::Arc;

use application::{
    AddParticipantUseCase, CreateMeetingUseCase, ListMeetingsUseCase, RescheduleMeetingUseCase,
};
use domain::MeetingRepository;
use infrastructure::InMemoryMeetingRepository;

/// Composition root wiring infrastructure adapters into application use cases.
pub struct AppContainer {
    pub create_meeting: CreateMeetingUseCase,
    pub list_meetings: ListMeetingsUseCase,
    pub add_participant: AddParticipantUseCase,
    pub reschedule_meeting: RescheduleMeetingUseCase,
}

impl AppContainer {
    /// Builds the dependency graph using default in-memory adapters.
    pub fn build() -> Self {
        let repository: Arc<dyn MeetingRepository + Send + Sync> =
            Arc::new(InMemoryMeetingRepository::new());

        Self {
            create_meeting: CreateMeetingUseCase::new(Arc::clone(&repository)),
            list_meetings: ListMeetingsUseCase::new(Arc::clone(&repository)),
            add_participant: AddParticipantUseCase::new(Arc::clone(&repository)),
            reschedule_meeting: RescheduleMeetingUseCase::new(repository),
        }
    }
}
