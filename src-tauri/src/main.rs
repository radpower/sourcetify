//! Desktop entry point for **Sourcetify**.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sourcetify_app::run();
}
