use signal_hook::{consts::SIGINT, iterator::Signals};
use std::{error::Error, thread, time::Duration};

fn main() -> Result<(), Box<dyn Error>> {
    let mut signals = Signals::new([SIGINT])?;

    println!("\x1b[?25l"); // hide cursor
    println!("\x1b[?1049h"); // enter alt screen
    println!("\x1b[48;5;17m\x1b[2J"); // color screen blue
    println!("Hello World!");

    thread::spawn(move || {
        for sig in signals.forever() {
            if sig == 2 {
                println!("\x1b[?1049l");
            }
        }
    });

    // Following code does the actual work, and can be interrupted by pressing
    // Ctrl-C. As an example: Let's wait a few seconds.
    thread::sleep(Duration::from_secs(2));
    println!("\x1b[?25h"); // hide cursor
    println!("\x1b[?1049l"); // exit alt screen

    Ok(())
}
