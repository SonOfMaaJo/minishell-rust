#![allow(dead_code, unused)]

#[derive(Clone)]
pub enum Tokens {
    WORD,
    ANDIF,
    AND,
    NOT,
    ORIF,
    OR,
    SEMICOLON,
    PIPE,
    NONE,
    REDIRIN,
    REDIROUT,
    HEREDOC,
    APPEND,
}


#[derive(Clone)]
pub struct Redirection {
    pub file: String,
    pub redir: Tokens,
}

pub struct Token {
   pub typetok: Tokens,
    pub value: String,
}

#[derive(Debug)]
pub enum ShellError {
    EmptyCommand,
    UnclosedQuotes,
    PipeAtEnd,
    UnknownError(String)
}



fn ft_isspace(c: char) -> i32 {
    match c {
        ' ' | '\t' | '\n' | '\r' => 1,
        _ => 0,
    }
}

fn get_token_type_redir(c: Option<char>, next: Option<char>, input: &String, i: &mut usize) -> Tokens {
    match (c, next) {
        (Some('<'), Some('<'))  => {
            *i += 1;
            Tokens::HEREDOC
        }
        (Some('<'), _)          => Tokens::REDIRIN,
        (Some('>'), Some('>'))  => {
            *i += 1;
            Tokens::APPEND
        }
        (Some('>'), _)          => Tokens::REDIROUT,
        (_, _)                  => Tokens::WORD,
    }
}

fn get_token_type(input: &String, i: &mut usize) -> Tokens {
    let c = (*input).chars().nth(*i);
    let next = (*input).chars().nth(*i + 1);

    match (c, next) {
        (Some('&'), Some('&'))  => {
            *i += 1;
            Tokens::ANDIF
        }
        (Some('&'), _)          => Tokens::AND,
        (Some('|'), Some('|'))  => {
            *i += 1;
            Tokens::ORIF
        }
        (Some('|'), _)          => Tokens::PIPE,
        (Some('!'), _)          => Tokens::NOT,
        (Some(';'), _)          => Tokens::SEMICOLON,
        _                       => get_token_type_redir(c, next, input, i)
    }
}

fn is_operator(c: char) -> i32 {
    match c {
        '|' | '<' | '>' | '&' => 1,
        _                     => 0,
    }
}

fn is_quote(c: char) -> i32 {
    if c == '"' || c == '\'' {
        return 1;
    }
    return 0;
}

fn read_word(input: &String, i: &mut usize) -> Result<String, ShellError>
{
    let mut buffer = String::new();
    let mut quote: char;

    while let Some(c) = (*input).chars().nth(*i) {
        if ft_isspace(c) == 1 || is_operator(c) == 1 {
            break;
        }
        if is_quote(c) == 1 {
            quote = c;
            *i += 1;
            while let Some(a) = (*input).chars().nth(*i) {
                if a == quote {
                    break;
                }
                buffer.push(a);
                *i += 1;
            }
            let b = (*input).chars().nth(*i);
            match b {
                Some(a) => {
                    *i += 1;
                    buffer.push(a);
                }
                None => {
                    return Err(ShellError::UnclosedQuotes);
                }
            }
         }
        else {
            *i += 1;
            buffer.push(c);
        }
    }
    Ok(buffer)
}

fn get_token_value(token: &Tokens) -> String {
    match *token {
        Tokens::PIPE => String::from("|"),
        Tokens::REDIRIN => String::from("<"),
        Tokens::REDIROUT => String::from(">"),
        Tokens::APPEND  => String::from(">>"),
        Tokens::HEREDOC => String::from("<<"),
        Tokens::SEMICOLON => String::from(";"),
        Tokens::AND => String::from("&"),
        Tokens::ANDIF => String::from("&&"),
        Tokens::ORIF => String::from("||"),
        Tokens::NOT => String::from("!"),
        _ => String::from(""),
    }
}

pub fn lexer(input: String) -> Result<Vec<Token>, ShellError>
{
    let mut i = 0;
    let mut tokens: Vec<Token> = Vec::new();

    while let Some(c) = input.chars().nth(i) {
        while let Some(c) = input.chars().nth(i)
        {
            if ft_isspace(c) == 1
            {
                i += 1;
                continue;
            }
            break;
        }
        if None == input.chars().nth(i) {
            return Ok(tokens);
        }
        let token = get_token_type(&input, &mut i);
        match token {
            Tokens::WORD => {
                let word = read_word(&input, &mut i);
                match word {
                    Ok(buffer) => {
                        tokens.push(Token { typetok: Tokens::WORD, value: buffer});
                    }
                    _       => {
                        return Err(ShellError::UnclosedQuotes);
                    }
                   }
            }
            tok @ _      => {
                let word = get_token_value(&tok);
                tokens.push(Token {typetok: tok, value: word});
                i += 1;
            }
        }
    }
    Ok(tokens)
}
