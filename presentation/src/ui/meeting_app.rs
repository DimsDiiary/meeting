use eframe::egui;

use application::MeetingOutput;

use crate::controllers::meeting_controller::MeetingController;

/// Desktop GUI application state for the Meeting Scheduler screen.
pub struct MeetingApp {
    controller: MeetingController,
    meetings: Vec<MeetingOutput>,
    selected_id: Option<String>,
    new_id: String,
    new_title: String,
    new_scheduled_at: String,
    new_participants: String,
    reschedule_time: String,
    participant_name: String,
    status: Option<(bool, String)>,
}

impl MeetingApp {
    /// Creates a new [`MeetingApp`] initialized with the current meetings list.
    pub fn new(controller: MeetingController) -> Self {
        let mut app = Self {
            controller,
            meetings: Vec::new(),
            selected_id: None,
            new_id: "mtg-2".to_string(),
            new_title: String::new(),
            new_scheduled_at: "2026-12-16T15:00:00Z".to_string(),
            new_participants: String::new(),
            reschedule_time: String::new(),
            participant_name: String::new(),
            status: None,
        };
        app.seed_initial_meeting();
        app.refresh_meetings();
        app
    }

    /// Returns the currently loaded meetings for rendering or testing.
    pub fn meetings(&self) -> &[MeetingOutput] {
        &self.meetings
    }

    /// Returns the currently selected meeting identifier, if any.
    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    /// Returns the latest status `(is_ok, message)` banner, if any.
    pub fn status(&self) -> Option<(bool, &str)> {
        self.status
            .as_ref()
            .map(|(ok, msg)| (*ok, msg.as_str()))
    }

    fn seed_initial_meeting(&mut self) {
        if self.controller.list().is_ok_and(|list| list.is_empty()) {
            let _ = self.controller.schedule(
                "mtg-1",
                "Kickoff Meeting",
                "2026-12-16T12:00:00Z",
                vec!["Alice".to_string(), "Bob".to_string()],
            );
        }
    }

    /// Reloads all meetings from the controller and preserves selection when valid.
    pub fn refresh_meetings(&mut self) {
        match self.controller.list() {
            Ok(list) => {
                self.meetings = list;
                let selection_exists = self
                    .selected_id
                    .as_ref()
                    .is_some_and(|id| self.meetings.iter().any(|m| &m.id == id));

                if !selection_exists {
                    self.selected_id = self.meetings.first().map(|m| m.id.clone());
                    self.sync_selected_inputs();
                }
            }
            Err(err) => self.set_error(err.to_string()),
        }
    }

    fn sync_selected_inputs(&mut self) {
        if let Some(selected) = self.selected_meeting() {
            self.reschedule_time = selected.scheduled_at.clone();
        } else {
            self.reschedule_time.clear();
        }
    }

    fn selected_meeting(&self) -> Option<&MeetingOutput> {
        let id = self.selected_id.as_ref()?;
        self.meetings.iter().find(|m| &m.id == id)
    }

    fn set_ok(&mut self, message: impl Into<String>) {
        self.status = Some((true, message.into()));
    }

    fn set_error(&mut self, message: impl Into<String>) {
        self.status = Some((false, message.into()));
    }

    /// Schedules a meeting from the current create-form state.
    pub fn submit_create_form(&mut self) {
        let participants: Vec<String> = self
            .new_participants
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(ToString::to_string)
            .collect();

        match self.controller.schedule(
            &self.new_id,
            &self.new_title,
            &self.new_scheduled_at,
            participants,
        ) {
            Ok(created) => {
                self.selected_id = Some(created.id.clone());
                self.new_title.clear();
                self.new_participants.clear();
                self.new_id = format!("mtg-{}", self.meetings.len() + 2);
                self.refresh_meetings();
                self.sync_selected_inputs();
                self.set_ok(format!("Scheduled meeting '{}'", created.title));
            }
            Err(err) => self.set_error(err.to_string()),
        }
    }

    /// Adds a participant to the currently selected meeting.
    pub fn submit_add_participant(&mut self) {
        let Some(meeting_id) = self.selected_id.clone() else {
            self.set_error("Select a meeting first");
            return;
        };

        match self
            .controller
            .add_participant(&meeting_id, &self.participant_name)
        {
            Ok(updated) => {
                self.participant_name.clear();
                self.refresh_meetings();
                self.set_ok(format!("Added participant to '{}'", updated.title));
            }
            Err(err) => self.set_error(err.to_string()),
        }
    }

    /// Reschedules the currently selected meeting.
    pub fn submit_reschedule(&mut self) {
        let Some(meeting_id) = self.selected_id.clone() else {
            self.set_error("Select a meeting first");
            return;
        };

        match self
            .controller
            .reschedule(&meeting_id, &self.reschedule_time)
        {
            Ok(updated) => {
                self.refresh_meetings();
                self.sync_selected_inputs();
                self.set_ok(format!(
                    "Rescheduled '{}' to {}",
                    updated.title, updated.scheduled_at
                ));
            }
            Err(err) => self.set_error(err.to_string()),
        }
    }

    fn render_status_banner(&self, ui: &mut egui::Ui) {
        if let Some((is_ok, message)) = &self.status {
            let color = if *is_ok {
                egui::Color32::from_rgb(70, 190, 110)
            } else {
                egui::Color32::from_rgb(225, 85, 85)
            };
            ui.colored_label(color, message);
            ui.add_space(6.0);
        }
    }

    fn render_create_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("Schedule New Meeting");
        ui.add_space(4.0);

        egui::Grid::new("create_meeting_grid")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("Meeting ID:");
                ui.text_edit_singleline(&mut self.new_id);
                ui.end_row();

                ui.label("Title:");
                ui.text_edit_singleline(&mut self.new_title);
                ui.end_row();

                ui.label("Scheduled At:");
                ui.text_edit_singleline(&mut self.new_scheduled_at);
                ui.end_row();

                ui.label("Participants (comma-sep):");
                ui.text_edit_singleline(&mut self.new_participants);
                ui.end_row();
            });

        ui.add_space(6.0);
        if ui.button("Schedule Meeting").clicked() {
            self.submit_create_form();
        }
    }

    fn render_meetings_list(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!("Scheduled Meetings ({})", self.meetings.len()));
        ui.add_space(4.0);

        if self.meetings.is_empty() {
            ui.label("No meetings scheduled yet.");
            return;
        }

        let mut clicked_id: Option<String> = None;
        egui::ScrollArea::vertical()
            .id_salt("meetings_scroll")
            .max_height(260.0)
            .show(ui, |ui| {
                for meeting in &self.meetings {
                    let is_selected = self.selected_id.as_deref() == Some(meeting.id.as_str());
                    let label = format!(
                        "[{}] {} — {}",
                        meeting.id, meeting.title, meeting.scheduled_at
                    );
                    if ui.selectable_label(is_selected, label).clicked() {
                        clicked_id = Some(meeting.id.clone());
                    }
                }
            });

        if let Some(id) = clicked_id {
            self.selected_id = Some(id);
            self.sync_selected_inputs();
        }
    }

    fn render_selected_details(&mut self, ui: &mut egui::Ui) {
        ui.heading("Manage Selected Meeting");
        ui.add_space(4.0);

        let Some(selected) = self.selected_meeting().cloned() else {
            ui.label("Select a meeting from the list to manage it.");
            return;
        };

        ui.label(format!("ID: {}", selected.id));
        ui.label(format!("Title: {}", selected.title));
        ui.label(format!("Scheduled At: {}", selected.scheduled_at));
        let participants_text = if selected.participants.is_empty() {
            "None".to_string()
        } else {
            selected.participants.join(", ")
        };
        ui.label(format!("Participants: {participants_text}"));

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("New Time:");
            ui.text_edit_singleline(&mut self.reschedule_time);
            if ui.button("Reschedule").clicked() {
                self.submit_reschedule();
            }
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Participant:");
            ui.text_edit_singleline(&mut self.participant_name);
            if ui.button("Add Participant").clicked() {
                self.submit_add_participant();
            }
        });
    }
}

impl eframe::App for MeetingApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Meeting Scheduler");
            ui.separator();
            self.render_status_banner(ui);

            ui.columns(2, |columns| {
                self.render_create_section(&mut columns[0]);
                columns[0].add_space(12.0);
                columns[0].separator();
                columns[0].add_space(6.0);
                self.render_meetings_list(&mut columns[0]);

                self.render_selected_details(&mut columns[1]);
            });
        });
    }
}
