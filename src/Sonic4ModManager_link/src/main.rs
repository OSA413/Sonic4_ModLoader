use std::{process::Command, thread, time::Duration};

static PROGRAM: &str = "bin/Sonic4ModManager";

fn main() {
    println!("Launching {PROGRAM}...");
    let process = Command::new(PROGRAM).spawn();
    match process {
        Ok(_) => {
            thread::sleep(Duration::from_secs(2));
            hide_console::hide_console()
        },
        Err(e) => {
            println!("Error launching the program: {e}");
            thread::sleep(Duration::from_secs(10));
        },
    }
}