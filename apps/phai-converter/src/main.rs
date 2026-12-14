//! แปลงโค้ดไผ่ · Phai Converter. Made with Phai Studio: `main_window.phf` is the window's design,
//! `main_window_ui.rs` what Phai Studio writes from it, and `main_window.rs` what its controls do.
//! Copyright (c) 2026 Phai Family by Monrak Net (Kirati Kittikhun)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_window;
mod main_window_ui;
mod run;

fn main() {
    main_window_ui::MainWindowUi::run(main_window::MainWindow::default());
}
