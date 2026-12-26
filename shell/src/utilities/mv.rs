// Moves and renames files.
use std::fs;

pub fn mv(args: &[String]) {
    if args.len() != 2 {
        eprintln!("mv: expected source and destination");
        return;
    }

    let source = &args[0];
    let destination = &args[1];

    match fs::rename(source, destination) {
        Ok(()) => {}
        Err(error) => {
            eprintln!("mv: {}", error);
        }
    }
}