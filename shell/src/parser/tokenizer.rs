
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
    let mut quote = None;

    for c in input.chars() {
        match c {
            ' ' | '\t' | '\n' if quote.is_none() => {
                if !word.is_empty() {
                    tokens.push(Token::Word(word.clone()));
                    word.clear();
                }
            }

            '\'' | '"' if quote.is_none() => {
                quote = Some(c);
            }

            '\'' | '"' if quote == Some(c) => {
                quote = None;
            }

            '|' | '<' | '>' if quote.is_none() => {
                if !word.is_empty() {
                    tokens.push(Token::Word(word.clone()));
                    word.clear();
                }

                match c {
                    '|' => tokens.push(Token::Pipe),
                    '<' => tokens.push(Token::InputRedirect),
                    '>' => {
                        if tokens.last() == Some(&Token::OutputRedirect) {
                            tokens.pop();
                            tokens.push(Token::AppendRedirect);
                        } else {
                            tokens.push(Token::OutputRedirect);
                        }
                    }
                    _ => {}
                }
            }

            _ => word.push(c),
        }
    }

    if quote.is_some() {
        return Err("unclosed quote".to_string());
    }

    if !word.is_empty() {
        tokens.push(Token::Word(word));
    }

    Ok(tokens)
}
