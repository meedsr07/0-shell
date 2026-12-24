use std::env;
use std::path::PathBuf;

use crate::command::Command;
use nix::sys::wait::{waitpid, WaitStatus};
use nix::unistd::{execve, fork, ForkResult};
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;

pub fn find_binary(name: &str) -> Option<PathBuf> {
    let exe_path = env::current_exe().ok()?;
    let bin_dir = exe_path.parent()?;
    let candidate = bin_dir.join(name);

    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

pub fn run_command(cmd: &Command) -> i32 {
    let Some(bin_path) = find_binary(&cmd.program) else {
        eprintln!("Command '{}' not found", cmd.program);
        return 127;
    };

    let c_path = CString::new(bin_path.as_os_str().as_bytes()).unwrap();
    let mut c_args = vec![CString::new(cmd.program.as_str()).unwrap()];
    for arg in &cmd.args {
        c_args.push(CString::new(arg.as_str()).unwrap());
    }
    let c_env: Vec<CString> = std::env::vars()
        .map(|(k, v)| CString::new(format!("{}={}", k, v)).unwrap())
        .collect();

    // SAFETY: 0-shell is single-threaded, so calling fork() is safe here.
    match unsafe { fork() } {
        Ok(ForkResult::Parent { child }) => match waitpid(child, None) {
            Ok(WaitStatus::Exited(_, code)) => code,
            Ok(WaitStatus::Signaled(_, sig, _)) => 128 + sig as i32,
            _ => 1,
        },
        Ok(ForkResult::Child) => {
            let _ = execve(&c_path, &c_args, &c_env);
            eprintln!("Command '{}' not found", cmd.program);
            std::process::exit(127);
        }
        Err(e) => {
            eprintln!("0-shell: fork failed: {}", e);
            1
        }
    }
}

