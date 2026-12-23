use nix::fcntl::{open, OFlag};
use nix::sys::stat::Mode;
use nix::unistd::{dup2, close};
use std::os::fd::AsFd;

pub fn redirect_output(command: &Command) {
    let target = &command.redirections[0].target;
    let kind = command.redirections[0].kind;

    let flags = match kind {
        RedirectionType::Output => {
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_TRUNC
        }
        RedirectionType::Append => {
            OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_APPEND
        }
        _ => return,
    };

    let fd = match open(target.as_str(), flags, Mode::from_bits_truncate(0o644)) {
        Ok(fd) => fd,
        Err(error) => {
            eprintln!("Redirection error: {}", error);
            return;
        }
    };

    if let Err(error) =  dup2(&fd, std::io::stdout().as_fd()) {
        eprintln!("Dup2 error: {}", error);
        return;
    }
    close(fd);
}