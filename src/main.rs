use gtk4::gio::{ApplicationFlags, Application};
use gtk4::prelude::*; // <- brings in ApplicationExt, ApplicationCommandLineExt, ApplicationExtManual

fn main() {
    // Create a GApplication with the same ID as Walker
    let app = Application::builder()
        .application_id("dev.benz.walker")
        .flags(ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();

    // Run the application (forwards args to the primary instance if it exists)
    let status = app.run();
    std::process::exit(0
        );
}
