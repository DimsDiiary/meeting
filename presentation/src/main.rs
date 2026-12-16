#![cfg_attr(not(test), windows_subsystem = "windows")]

use presentation::launch_gui;

fn main() {
    if let Err(err) = launch_gui() {
        eprintln!("Failed to open Meeting Scheduler window: {err}");
        std::process::exit(1);
    }
}
