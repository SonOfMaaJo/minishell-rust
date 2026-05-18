#![allow(dead_code, unused)]
use crate::lexing;
use std::iter::Peekable;
use std::vec::IntoIter;

#[derive(Clone)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
    pub redirections: Vec<lexing::Redirection>,
}

impl Command {
    pub fn new() -> Self {
        Command {
            name: String::new(),
            args: Vec::new(),
            redirections: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.name.is_empty() && self.redirections.is_empty()
    }
}

pub fn parsing(tokens: Vec<lexing::Token>) -> Result<Vec<Command>, lexing::ShellError> {
    let mut commands = Vec::new();
    let mut current_cmd = Command::new();

    // On transforme le Vec en un itérateur "Peekable" pour voir les tokens futurs
    let mut it = tokens.into_iter().peekable();

    while let Some(token) = it.next() {
        match token.typetok {
            // Un mot : soit le nom de la commande, soit un argument
            lexing::Tokens::WORD => {
                if current_cmd.name.is_empty() {
                    current_cmd.name = token.value;
                } else {
                    current_cmd.args.push(token.value);
                }
            }

            // Un Pipe : on finit la commande actuelle et on en prépare une nouvelle
            lexing::Tokens::PIPE => {
                if current_cmd.is_empty() {
                    return Err(lexing::ShellError::UnknownError("Syntax error: empty command near pipe".into()));
                }
                commands.push(current_cmd);
                current_cmd = Command::new();
            }

            // Tout le reste est considéré comme une redirection (<, >, >>, <<)
            redir_type => {
                // On regarde le prochain token pour le nom du fichier
                if let Some(next_token) = it.next() {
                    if let lexing::Tokens::WORD = next_token.typetok {
                        current_cmd.redirections.push(lexing::Redirection {
                            file: next_token.value,
                            redir: redir_type,
                        });
                    } else {
                        return Err(lexing::ShellError::UnknownError("Syntax error: expected file after redirection".into()));
                    }
                } else {
                    return Err(lexing::ShellError::UnknownError("Syntax error: expected file after redirection".into()));
                }
            }
        }
    }

    // Gestion de la dernière commande après la boucle
    if !current_cmd.is_empty() {
        if current_cmd.name.is_empty() && !current_cmd.redirections.is_empty() {
            // Cas particulier : "> file" sans commande (valide dans certains shells)
            commands.push(current_cmd);
        } else if !current_cmd.name.is_empty() {
            commands.push(current_cmd);
        }
    } else if !commands.is_empty() {
        // Si on finit sur un pipe (ex: "ls |")
        return Err(lexing::ShellError::PipeAtEnd);
    }

    if commands.is_empty() {
        return Err(lexing::ShellError::UnknownError("Empty command".into()));
    }

    Ok(commands)
}
