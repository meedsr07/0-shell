use std::env;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let output = args.join(" ");

    if let Err(e) = writeln!(io::stdout(), "{}", output) {
        eprintln!("echo: {}", e);
        std::process::exit(1);
    }
}