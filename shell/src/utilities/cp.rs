// Copies files.
use std::fs;

pub fn cp(args: &[String]) {
    if args.len() != 2 {
        eprintln!("cp: expected source and destination");
        return;
    }

    let source = &args[0];
    let destination = &args[1];

    match fs::copy(source, destination) {
        Ok(_) => {}
        Err(error) => {
            eprintln!("cp: {}", error);
        }
    }
}