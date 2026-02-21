use signal_hook::{consts::SIGINT, iterator::Signals};
use std::{thread, time::Duration};

fn main() {
    let mut signals = Signals::new([SIGINT]).unwrap();

    println!("\x1b[?25l"); // hide cursor
    println!("\x1b[?1049h"); // enter alt screen

    thread::spawn(|| {
        let colors: Vec<&'static str> = vec![
            "\x1b[48;2;255;0;0m\x1b[2J",
            "\x1b[48;2;0;255;0m\x1b[2J",
            "\x1b[48;2;0;0;255m\x1b[2J",
        ];

        let cycling_iter = colors.iter().cycle();

        for val in cycling_iter {
            println!("{}", val);
            if val == &"\x1b[48;2;0;255;0m\x1b[2J" {
                println!("\x1b[12;40H\x1b[30mHello World! (Ctrl + C) to quit\x1b[0m");
            } else {
                println!("\x1b[12;40H\x1b[37mHello World! (Ctrl + C) to quit\x1b[0m");
            }
            thread::sleep(Duration::from_secs(1));
        }
    });

    for sig in signals.forever() {
        // quit when Ctrl + C is pressed
        if sig == 2 {
            println!("\x1b[?25h"); // show cursor
            println!("\x1b[?1049l");
            return;
        }
    }
}
