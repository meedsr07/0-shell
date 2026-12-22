# Shell Project Structure

## Parser

| File | Responsibility |
|---|---|
| `tokenizer.rs` | Splits input into tokens while respecting quotes |
| `parser.rs` | Analyzes tokens and identifies commands and pipelines |
| `ast.rs` | Defines `Command`, `Pipeline` and `Redirection` |
| `errors.rs` | Parsing errors |
| `mod.rs` | Organizes and exposes the module |

## Redirections

| File | Responsibility |
|---|---|
| `input.rs` | Implements `<` |
| `output.rs` | Implements `>` |
| `append.rs` | Implements `>>` |
| `errors.rs` | File opening and redirection errors |

## Pipeline

| File | Responsibility |
|---|---|
| `executor.rs` | Connects commands using `pipe()` |
| `errors.rs` | Pipe creation and setup errors |

## Utilities

| File | Responsibility |
|---|---|
| `cat.rs` | Reads files and displays their contents |
| `mkdir.rs` | Creates directories |
| `cp.rs` | Copies files |
| `rm.rs` | Removes files |
| `mv.rs` | Moves and renames files |

## AST Structure

These types are the link between the parser and the executor.

```rust
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub redirections: Vec<Redirection>,
}

pub struct Pipeline {
    pub commands: Vec<Command>,
}

pub enum ShellCommand {
    Single(Command),
    Pipeline(Pipeline),
}

pub enum RedirectionType {
    Input,
    Output,
    Append,
}

pub struct Redirection {
    pub kind: RedirectionType,
    pub target: String,
}
```

## Execution Flow

```text
User Input
    |
Tokenizer -> Parser -> AST
    |
ShellCommand
    |-- Single Command    -> Redirections
    |-- Pipeline          -> Multiple Commands
    |
Executor Integration
```