// Removes files.
use std::fs;

pub fn rm(args: &[String]) {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }

    let mut recursive = false;
    let mut files = Vec::new();

    for arg in args {
        if arg == "-r" {
            recursive = true;
        } else {
            files.push(arg);
        }
    }

    if files.is_empty() {
        eprintln!("rm: missing operand");
        return;
    }

    for path in files {
        let result = if recursive {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };

        if let Err(error) = result {
            eprintln!("rm: cannot remove '{}': {}", path, error);
        }
    }
}