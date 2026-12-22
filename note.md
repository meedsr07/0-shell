## Unix-like
- Unix-like systems are operating systems that behave similarly to the original UNIX operating system and follow many of its design principles.

## POSIX 
- Portable Operating System Interface.
- It is a family of standards that defines how an operating system should behave and how programs should interact with the operating system.
- POSIX is a set of rules that allows software to work across different Unix-like operating systems without needing completely different code for each system.


## system calls 
- System Calls are mechanisms that allow a program to request services from the operating system's kernel.

## File Descriptors
- A file descriptor (FD) is a non-negative integer that a Unix-like operating system assigns to a running process to identify an open input/output resource.

When a program runs, it becomes a process in memory, and the OS kernel assigns it a unique PID (Process ID) to identify it.

Inside each process, the kernel uses File Descriptors (FDs)—small non-negative integers—to track open I/O resources like files, sockets, and pipes.

By default, every process starts with three standard FDs already open: 0 (stdin), 1 (stdout), and 2 (stderr).

Whenever the process opens a new file or network socket, the kernel assigns the next available integer (3, 4, 5, etc.) to its FD table.

In short, the PID identifies the process itself to the kernel, while FDs identify the open resources inside that process.