use std::env;
use std::io::{self, Write};

fn main() {
    match env::current_dir() {
        Ok(path) => {
            if let Err(e) = writeln!(io::stdout(), "{}", path.display()) {
                eprintln!("pwd: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("pwd: {}", e);
            std::process::exit(1);
        }
    }
}