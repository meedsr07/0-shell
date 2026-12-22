use crate::command::{Command, Pipeline, Redirection, RedirectionType};
use crate::parser::tokenizer::Token;

pub fn parse(tokens: &[Token]) -> Result<Pipeline, String> {
    let mut commands = Vec::new();
    let mut program = String::new();
    let mut args = Vec::new();
    let mut redirections = Vec::new();
    let mut redirect: Option<RedirectionType> = None;

    for token in tokens {
        match token {
            Token::Word(word) => {
                if let Some(kind) = redirect.take() {
                    redirections.push(Redirection {
                        kind,
                        target: word.clone(),
                    });
                } else if program.is_empty() {
                    program = word.clone();
                } else {
                    args.push(word.clone());
                }
            }

            Token::InputRedirect => {
                if redirect.is_some() {
                    return Err("missing redirection target".to_string());
                }
                redirect = Some(RedirectionType::Input);
            }

            Token::OutputRedirect => {
                if redirect.is_some() {
                    return Err("missing redirection target".to_string());
                }
                redirect = Some(RedirectionType::Output);
            }

            Token::AppendRedirect => {
                if redirect.is_some() {
                    return Err("missing redirection target".to_string());
                }
                redirect = Some(RedirectionType::Append);
            }

            Token::Pipe => {
                if redirect.is_some() {
                    return Err("missing redirection target".to_string());
                }

                if program.is_empty() {
                    return Err("empty command".to_string());
                }

                commands.push(Command {
                    program: program.clone(),
                    args: args.clone(),
                    redirections: redirections.clone(),
                });

                program.clear();
                args.clear();
                redirections.clear();
            }
        }
    }

    if redirect.is_some() {
        return Err("missing redirection target".to_string());
    }

    if program.is_empty() {
        return Err("empty command".to_string());
    }

    commands.push(Command {
        program,
        args,
        redirections,
    });

    Ok(Pipeline { commands })
}
