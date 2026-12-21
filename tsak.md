# Developer 2 — Pipes, Redirections & Signals

## 1. Your Responsibility

Your job is to implement communication between processes, input/output redirections, and signal handling in the 0-Shell project.

You are responsible for:

- Input redirection (`<`)
- Output redirection (`>`)
- Append redirection (`>>`)
- Pipelines (`|`)
- Process synchronization for pipelines
- Signal handling (`Ctrl+C`)

You will work with POSIX system calls using Rust (`nix` or `libc`).

## 2. Concepts to Learn

Before coding, understand these concepts:

### Processes
- `fork()` — Create a child process.
- `execve()` — Execute a program inside a process.
- `waitpid()` — Wait for a child process to finish.

### File Descriptors
- `stdin` = 0
- `stdout` = 1
- `stderr` = 2

### POSIX System Calls

| System Call | Purpose |
|---|---|
| `pipe()` | Create communication channel between processes |
| `dup2()` | Redirect stdin or stdout |
| `open()` | Open or create files |
| `close()` | Close file descriptors |
| `fork()` | Create child processes |
| `execve()` | Execute commands |
| `waitpid()` | Wait for processes |
| `sigaction()` | Handle signals such as Ctrl+C |

## 3. Implementation Steps

### Step 1 — Understand File Descriptors
Learn how stdin, stdout, and stderr work.

Understand how `open()`, `dup2()`, and `close()` work.

### Step 2 — Input Redirection (`<`)
Example:

```bash
cat < file.txt
```

Tasks:
- Open the input file using `open()`.
- Redirect the file descriptor to stdin using `dup2()`.
- Close the original file descriptor.
- Execute the command.
- Handle errors if the file does not exist.

### Step 3 — Output Redirection (`>`)
Example:

```bash
echo Hello > file.txt
```

Tasks:
- Create or open the output file.
- Truncate the file if it already exists.
- Redirect stdout to the file using `dup2()`.
- Close the original file descriptor.
- Execute the command.

### Step 4 — Append Redirection (`>>`)
Example:

```bash
echo World >> file.txt
```

Tasks:
- Open or create the file in append mode.
- Redirect stdout using `dup2()`.
- Execute the command without deleting existing content.

### Step 5 — Implement Pipelines (`|`)
Example:

```bash
ls | cat
```

Tasks:
- Create a pipe using `pipe()`.
- Create the required child processes using `fork()`.
- Connect the first command's stdout to the pipe's write end.
- Connect the next command's stdin to the pipe's read end.
- Use `dup2()` to connect file descriptors.
- Close all unused file descriptors.
- Wait for all child processes using `waitpid()`.

The implementation must support pipelines with multiple commands:

```bash
ls | cat | wc -l
```

### Step 6 — Handle Signals
Implement Ctrl+C handling using `sigaction()`.

Requirements:
- Ctrl+C should interrupt the foreground command.
- The shell itself must remain alive.
- The user must be able to execute another command afterward.

### Step 7 — Error Handling
Handle:
- Missing input files.
- Permission errors.
- Invalid redirections.
- Failed pipe creation.
- Failed process creation.
- Failed file descriptor duplication.

If a redirection fails, do not execute the command.

### Step 8 — Testing

Test these commands:

```bash
echo Hello > file.txt
cat < file.txt
echo World >> file.txt
cat < file.txt
ls | cat
ls | cat | wc -l
cat < missing.txt
ls | 
```

Also verify:
- Existing file content is preserved by `>>`.
- `>` truncates existing content.
- The shell survives Ctrl+C.
- No child processes remain as zombies.
- Pipelines do not hang.

## 4. Important Rules

- Do not use `std::process::Command`.
- Use POSIX system calls through `nix` or `libc`.
- Always close unused file descriptors.
- Do not execute commands if redirection setup fails.
- Wait for all children in a pipeline.
- Coordinate with Developer 1 about the shared command/parser structures.

## 5. Expected Result

At the end, Developer 2 should deliver a working implementation of:

- Input/output redirections.
- Append redirection.
- Multi-command pipelines.
- Correct process synchronization.
- Ctrl+C signal handling.
- Proper error handling and file descriptor management.

**Important:** Agree on the shared data structures with Developer 1 before integrating your implementation. You can develop and test your pipeline and redirection logic independently using test commands and predefined command structures.




أنصحك باتباع هذا الترتيب:
1. فهم File Descriptors
   
   افهم stdin = 0 وstdout = 1 وstderr = 2، وتعلم open() وdup2() وclose().
2. Input Redirection
   
   نفذ cat < file.txt.
3. Output Redirection
   
   نفذ echo Hello > file.txt.
4. Append Redirection
   
   نفذ echo World >> file.txt.
5. Pipeline بسيطة
   
   نفذ ls | cat.
6. Pipeline متعددة
   
   نفذ ls | cat | wc -l.
7. Signals
   
   تعامل مع Ctrl+C باستعمال SIGINT.
8. الاختبارات
   
   اختبر الأخطاء، وتأكد من عدم وجود عمليات معلقة أو Zombie Processes.