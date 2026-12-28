//! Notepad from Kliar — простой блокнот для Linux в духе Windows Notepad.

mod document;
mod input;
mod menu;
mod style;
mod syntax;
mod window;

use std::ffi::OsString;

use gtk::gio;
use gtk::prelude::*;

pub const APP_ID: &str = "io.github.kliar.NotepadFromKliar";
pub const APP_NAME: &str = "Notepad from Kliar";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_ICON: &str = "io.github.kliar.NotepadFromKliar";

fn main() -> gtk::glib::ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() == 2 {
        if let Some("--version" | "-V") = args[1].to_str() {
            println!("{APP_NAME} {APP_VERSION}");
            return gtk::glib::ExitCode::SUCCESS;
        }
    }

    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    app.connect_startup(|app| {
        gtk::glib::set_application_name(APP_NAME);
        gtk::glib::set_prgname(Some("notepad-from-kliar"));
        style::install();
        register_accelerators(app);
    });

    app.connect_activate(|app| {
        window::create(app, None);
    });

    // GApplication перенаправляет файлы уже запущенному экземпляру,
    // поэтому повторный двойной клик по файлу не плодит процессы.
    app.connect_open(|app, files, _hint| {
        if files.is_empty() {
            window::create(app, None);
        } else {
            for file in files {
                window::create(app, Some(file.clone()));
            }
        }
    });

    app.run()
}

fn register_accelerators(app: &gtk::Application) {
    let accels: &[(&str, &[&str])] = &[
        ("win.new-window", &["<Control>n"]),
        ("win.open", &["<Control>o"]),
        ("win.save", &["<Control>s"]),
        ("win.save-as", &["<Control><Shift>s"]),
        ("win.close", &["<Control>w", "<Control>q"]),
        ("win.undo", &["<Control>z"]),
        ("win.redo", &["<Control>y", "<Control><Shift>z"]),
        ("win.cut", &["<Control>x"]),
        ("win.copy", &["<Control>c"]),
        ("win.paste", &["<Control>v"]),
        ("win.find", &["<Control>f"]),
        ("win.replace", &["<Control>h"]),
        ("win.find-next", &["F3"]),
        ("win.select-all", &["<Control>a"]),
        ("win.insert-date", &["F5"]),
        (
            "win.zoom-in",
            &["<Control>plus", "<Control>equal", "<Control>KP_Add"],
        ),
        ("win.zoom-out", &["<Control>minus", "<Control>KP_Subtract"]),
        ("win.zoom-reset", &["<Control>0", "<Control>KP_0"]),
        ("win.fullscreen", &["F11"]),
    ];

    for (action, keys) in accels {
        app.set_accels_for_action(action, keys);
    }
}
