mod command;
mod parser;

use parser::parser::parse;
use parser::tokenizer::tokenize;
use std::io::{self, Write};

fn main() {
    println!(
        "     ██████╗         ███████╗██╗  ██╗███████╗██╗     ██╗     
    ██╔═████╗        ██╔════╝██║  ██║██╔════╝██║     ██║     
    ██║██╔██║█████╗  ███████╗███████║█████╗  ██║     ██║     
    ████╔╝██║╚════╝  ╚════██║██╔══██║██╔══╝  ██║     ██║     
    ╚██████╔╝        ███████║██║  ██║███████╗███████╗███████╗
     ╚═════╝         ╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝"
    );

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        let tokens = match tokenize(&input) {
            Ok(tokens) => tokens,
            Err(error) => {
                eprintln!("syntax error: {error}");
                continue;
            }
        };

        // Store the parsed command for later use.
        let command = match parse(&tokens) {
            Ok(command) => command,
            Err(error) => {
                eprintln!("syntax error: {error}");
                continue;
            }
        };
        println!("{:#?}", command);
    }
}
