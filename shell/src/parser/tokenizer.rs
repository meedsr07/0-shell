#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Word(String),
    Pipe,
    InputRedirect,
    OutputRedirect,
    AppendRedirect,
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' => {
                if !word.is_empty() {
                    tokens.push(Token::Word(word.clone()));
                    word.clear();
                }
            }

            '|' | '<' | '>' => {
                if !word.is_empty() {
                    tokens.push(Token::Word(word.clone()));
                    word.clear();
                }

                match c {
                    '|' => tokens.push(Token::Pipe),
                    '<' => tokens.push(Token::InputRedirect),
                    '>' => {
                        if chars.peek() == Some(&'>') {
                            chars.next();
                            tokens.push(Token::AppendRedirect);
                        } else {
                            tokens.push(Token::OutputRedirect);
                        }
                    }
                    _ => {}
                }
            }

            '\'' | '"' => {
                while let Some(ch) = chars.next() {
                    if ch == c {
                        break;
                    }
                    word.push(ch);
                }

                if !input.contains(c) {
                    return Err("unclosed quote".to_string());
                }
            }

            _ => word.push(c),
        }
    }

    if !word.is_empty() {
        tokens.push(Token::Word(word));
    }

    Ok(tokens)
}
