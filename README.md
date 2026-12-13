# 0-Shell

## About

0-Shell is a minimalist Unix-like shell developed in **Rust**.

The goal is to understand how Linux works internally by building a shell that executes programs, manages processes, connects commands through pipes, handles redirections, and interacts with the filesystem.

The project also requires implementing basic Unix utilities from scratch.

## Features

- Interactive command prompt.
- Process management using `fork`, `execve`, and `waitpid`.
- Built-in commands: `cd`, `exit`.
- Custom utilities: `echo`, `pwd`, `ls`, `cat`, `cp`, `rm`, `mv`, `mkdir`.
- Pipelines (`|`).
- Input/output redirection (`<`, `>`, `>>`).
- Command chaining (`;`).
- Signal handling (`Ctrl+C`, `Ctrl+D`).
- Error handling and exit statuses.

## Team Division

**Developer 1 — Shell Core**
- Prompt and command parser.
- Built-in commands.
- Process management.
- Pipelines and redirections.
- Command execution and signals.

**Developer 2 — Unix Utilities**
- Implement all eight Unix utilities.
- Filesystem operations.
- Command arguments and options.
- Utility testing.

## Concepts to Learn

1. **Linux Fundamentals:** Kernel, Shell, Terminal, System Calls.
2. **Process Management:** PID, `fork()`, `execve()`, `waitpid()`, Zombie Processes.
3. **File Descriptors:** stdin, stdout, stderr, `open()`, `close()`, `dup2()`.
4. **IPC:** Pipes and inter-process communication.
5. **Signals:** SIGINT, SIGTERM, `sigaction()`.
6. **Filesystem:** Files, directories, permissions, file operations.
7. **Rust:** Ownership, borrowing, structs, enums, error handling, unsafe Rust.
8. **Parsing:** Tokenization, arguments, quotes, command operators.

## Constraints

- Use Rust.
- Do not use `std::process::Command`.
- Do not execute existing system utilities or shells.
- Use POSIX system calls through `nix` or `libc`.
- Keep the shell single-threaded.
- Execute only utilities built within this project.

## Resources

- https://man7.org/linux/man-pages/
- https://doc.rust-lang.org/book/
- https://docs.rs/nix/latest/nix/
- https://busybox.net/

## Final Goal

Build a functional Unix-like shell from scratch and understand how Linux manages processes, executes programs, and handles communication between them.