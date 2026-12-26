// Creates directories.
use std::fs;

pub fn mkdir(args: &[String]) {
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return;
    }

    for path in args {
        match fs::create_dir(path) {
            Ok(()) => {}
            Err(error) => {
                eprintln!("mkdir: cannot create directory '{}': {}", path, error);
            }
        }
    }
}