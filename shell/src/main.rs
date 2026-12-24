mod exec;
mod parser;

use parser::Command;
use std::env;
use std::io::{self, Write};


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

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();
    let mut last_status = 0;

    loop {
        print!("$ ");
        let _ = io::stdout().flush();

        input.clear();
        match stdin.read_line(&mut input) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("0-shell: read error: {}", e);
                last_status = 1;
                continue;
            }
        }

        let pipelines = match parser::parse(&input) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{}", e);
                last_status = 2;
                continue;
            }
        };

        for pipeline in pipelines {
            if pipeline.commands.len() == 1 {
                let cmd = &pipeline.commands[0];
                if let Some(code) = run_builtin(cmd, last_status) {
                    last_status = code;
                } else {
                    last_status = exec::run_command(cmd);
                }
            } else {
                eprintln!("0-shell: pipelines are not implemented yet");
                last_status = 1;
            }
        }
    }
}