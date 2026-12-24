use nix::fcntl::{open, OFlag};
use nix::sys::stat::Mode;
use nix::unistd::{close, dup2};
use std::os::fd::AsFd;

pub fn redirect_output(command: &Command) {
    let target = &command.redirections[0].target;
    let kind = command.redirections[0].kind;

    let mut flags = OFlag::empty();
    flags.insert(OFlag::O_WRONLY);
    flags.insert(OFlag::O_CREAT);

    match kind {
        RedirectionType::Output => flags.insert(OFlag::O_TRUNC),
        RedirectionType::Append => flags.insert(OFlag::O_APPEND),
        _ => return,
    }

    let fd = match open(target.as_str(), flags, Mode::from_bits_truncate(0o644)) {
        Ok(fd) => fd,
        Err(error) => {
            eprintln!("Redirection error: {}", error);
            return;
        }
    };

    match dup2(&fd, std::io::stdout().as_fd()) {
        Ok(_)  => close(fd),
        Err(error) => {
            eprintln!("Dup2 error: {}", error);
            close(fd);
            return;
        }
    }
}