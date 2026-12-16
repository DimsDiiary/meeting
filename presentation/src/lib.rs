pub mod controllers;
pub mod di;
pub mod ui;

use controllers::meeting_controller::MeetingController;
use di::container::AppContainer;
use eframe::egui;
use ui::meeting_app::MeetingApp;

/// Launches the native desktop GUI window for the Meeting Scheduler.
pub fn launch_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Meeting Scheduler")
            .with_inner_size([880.0, 520.0])
            .with_min_inner_size([640.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Meeting Scheduler",
        options,
        Box::new(|_cc| {
            let controller = MeetingController::new(AppContainer::build());
            Ok(Box::new(MeetingApp::new(controller)))
        }),
    )
}
