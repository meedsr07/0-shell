use nix::fcntl::{open, OFlag};
use nix::sys::stat::Mode;
use nix::unistd::{dup2, close};
use std::os::fd::AsFd;

pub fn input_redirection(command : &Command) {
    let target = &command.redirections[0].target;

    let fd = match open(target.as_str(), OFlag::O_RDONLY, Mode::empty()) {
        Ok(fd) => fd,
        Err(error) => {
            eprintln!("Input redirection error: {}", error);
            return;
        }
    };
    if let Err(error) = dup2(&fd, std::io::stdin().as_fd()) {
        eprintln!("Dup2 error: {}", error);
        close(fd);
        return;
    }
    close(fd);
}