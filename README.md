# Meeting

A desktop **Meeting Scheduler** application built in Rust using **Clean Architecture** and an [`eframe`](https://crates.io/crates/eframe) (`egui`) native GUI.

## Features

- **Schedule meetings** with an ID, title, scheduled time, and initial participants
- **View scheduled meetings** sorted by meeting ID (starts with a seeded sample meeting `mtg-1`)
- **Reschedule** an existing meeting
- **Add participants** with duplicate and empty-value validation
- **Native Windows GUI** (`windows_subsystem = "windows"` when not running tests, so launching `meeting.exe` does not open a background terminal window)

## Architecture

This repository is structured as a Cargo workspace with compile-time dependency boundaries across layers:

```text
presentation  ──▶  application  ──▶  domain
      │                                ▲
      └──────▶  infrastructure  ───────┘
```

- **`domain/`** — Core entities (`Meeting`, `MeetingId`), `DomainError`, and the `MeetingRepository` output port trait. Has zero external dependencies.
- **`application/`** — Use cases (`CreateMeetingUseCase`, `ListMeetingsUseCase`, `AddParticipantUseCase`, `RescheduleMeetingUseCase`), DTOs, and `ApplicationError`. Depends only on `domain`.
- **`infrastructure/`** — Thread-safe `InMemoryMeetingRepository` implementing `MeetingRepository`. Depends only on `domain`.
- **`presentation/`** — Composition root (`AppContainer`), `MeetingController`, `MeetingApp` (`eframe::App`), and the `meeting` binary entry point.
- **`tests/`** — Centralized workspace test crate (`meeting-tests`) containing `domain_tests`, `application_tests`, `infrastructure_tests`, and `presentation_tests`.

## Project Structure

```text
meeting/
├── Cargo.toml
├── application/
│   └── src/
│       ├── dto/meeting_dto.rs
│       ├── errors.rs
│       └── use_cases/
│           ├── add_participant.rs
│           ├── create_meeting.rs
│           ├── list_meetings.rs
│           └── reschedule_meeting.rs
├── domain/
│   └── src/
│       ├── entities/meeting.rs
│       ├── errors.rs
│       └── repositories/meeting_repository.rs
├── infrastructure/
│   └── src/
│       └── persistence/in_memory_meeting_repository.rs
├── presentation/
│   └── src/
│       ├── controllers/meeting_controller.rs
│       ├── di/container.rs
│       ├── ui/meeting_app.rs
│       ├── lib.rs
│       └── main.rs
└── tests/
    ├── Cargo.toml
    ├── lib.rs
    ├── domain_tests.rs
    ├── application_tests.rs
    ├── infrastructure_tests.rs
    └── presentation_tests.rs
```

## Prerequisites

- Rust toolchain (`rustc` 1.94.0+ / Cargo, Rust edition `2024`)

## Usage

Run the desktop GUI application:

```powershell
cargo run
```

Build a release binary (`target/release/meeting.exe`):

```powershell
cargo build --release --bin meeting
```

## Testing

Run the full workspace test suite:

```powershell
cargo test --workspace
```

Run an individual test suite from `tests/`:

```powershell
cargo test -p meeting-tests --test domain_tests
cargo test -p meeting-tests --test application_tests
cargo test -p meeting-tests --test infrastructure_tests
cargo test -p meeting-tests --test presentation_tests
```
