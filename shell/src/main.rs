mod exec;
mod parser;

use parser::Command;
use std::env;

fn run_builtin(cmd: &Command, last_status: i32) -> Option<i32> {
    match cmd.name.as_str() {
        "cd" => {
            let target = match cmd.args.first() {
                Some(dir) => dir.clone(),
                None => match env::var("HOME") {
                    Ok(home) => home,
                    Err(_) => {
                        eprintln!("cd: HOME not set");
                        return Some(1);
                    }
                },
            };

            match env::set_current_dir(&target) {
                Ok(_) => Some(0),
                Err(e) => {
                    eprintln!("cd: {}: {}", target, e);
                    Some(1)
                }
            }
        }
        "exit" => {
            let code = cmd
                .args
                .first()
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(last_status);
            std::process::exit(code);
        }
        _ => None,
    }
}

fn main() {}
