use signal_hook::{consts::SIGINT, iterator::Signals};

fn main() {
    let mut signals = Signals::new([SIGINT]).unwrap();

    println!("\x1b[?25l"); // hide cursor
    println!("\x1b[?1049h"); // enter alt screen
    println!("\x1b[48;5;17m\x1b[2J"); // color screen blue
    println!("Hello World!");

    for sig in signals.forever() {
        // quit when Ctrl + C is pressed
        if sig == 2 {
            println!("\x1b[?25h"); // show cursor
            println!("\x1b[?1049l");
            return;
        }
    }
}
