mod application;
mod window;
mod models;
mod settings_dialog;
mod mod_attribution_dialog;
mod installation;
mod buffer_formatter;

use self::application::Sonic4ModManagerApplication;
use self::window::Sonic4ModManagerWindow;
use gtk::{gio, glib};
use adw::prelude::ApplicationExtManual;

const APP_ID: &str = "Sonic4ModLoader.Sonic4ModManager";

fn main() -> glib::ExitCode {
    common_gtk4::set_gsk_renderer_from_config();

    // Load resources
    gio::resources_register_include!("Sonic4ModManager.gresource")
        .expect("Failed to register resources.");

    // Create a new GtkApplication. The application manages our main loop,
    // application windows, integration with the window manager/compositor, and
    // desktop features such as file opening and single-instance applications.
    let app = Sonic4ModManagerApplication::new(APP_ID, &gio::ApplicationFlags::empty());

    // Run the application. This function will block until the application
    // exits. Upon return, we have our exit code to return to the shell. (This
    // is the code you see when you do `echo $?` after running a command in a
    // terminal.
    let args: [&str; 0] = [];
    app.run_with_args(&args)
}
