#![allow(dead_code, unused)]
use std::io::{self, Read , Write};
use minishell::utils;
use minishell::lexing;
use minishell::parser;
use std::process::{Command, Stdio, Child};
use tokio::signal::unix::{signal, SignalKind};
use signal_hook::consts::SIGINT;
use signal_hook::flag;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use std::fs::{File, OpenOptions};

fn  execute_pipeline(commands: Vec<parser::Command>) -> io::Result<()> {
    let mut previous_stdio: Option<Stdio> = None;
    let mut children = Vec::new();
    let commands_len = commands.len();

    for (i, cmd) in commands.into_iter().enumerate() {
        let is_last = i == commands_len - 1;
        
        // Configuration initiale du STDIN (Pipe précédent ou héritage)
        let mut final_stdin = previous_stdio.take().unwrap_or(Stdio::inherit());
        
        // Configuration initiale du STDOUT (Pipe suivant ou héritage)
        let mut final_stdout = if is_last {
            Stdio::inherit()
        } else {
            Stdio::piped()
        };

        // --- Gestion des Redirections ---
        for redir in cmd.redirections {
            match redir.redir {
                lexing::Tokens::REDIRIN => {
                    let file = File::open(redir.file)?;
                    final_stdin = Stdio::from(file);
                }
                lexing::Tokens::REDIROUT => {
                    let file = File::create(redir.file)?;
                    final_stdout = Stdio::from(file);
                }
                lexing::Tokens::APPEND => {
                    let file = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(redir.file)?;
                    final_stdout = Stdio::from(file);
                }
                _ => {} // Heredoc peut être ajouté ici
            }
        }

        let mut child = Command::new(cmd.name)
            .args(cmd.args)
            .stdin(final_stdin)
            .stdout(final_stdout)
            .spawn()?;

        if !is_last {
            if let Some(out) = child.stdout.take() {
                previous_stdio = Some(Stdio::from(out));
            }
        }
        children.push(child);
    }
    for mut child in children {
        child.wait()?;
    }
    Ok(())
}

fn main() {
    let mut commands: Result<Vec<parser::Command>, lexing::ShellError>;
    let running = Arc::new(AtomicBool::new(false));

    flag::register(SIGINT, Arc::clone(&running)).expect("Erreur signal");
    loop {
        running.store(false, Ordering::SeqCst);
        print!("minishell> ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                println!("\nexit");
                break;
            }
            Ok(_) => {
                if running.load(Ordering::SeqCst) {
                    println!();
                    continue;
                }
                let trimmed = input.trim();
                if trimmed == "exit" { break; }
                if trimmed.is_empty() { continue; }
                let tokens = lexing::lexer(trimmed.to_string());
                match tokens {
                    Ok(toks) => {
                        commands = parser::parsing(toks);
                    }
                    _ => {
                        println!("Minishell: unclosed quotes");
                        continue;
                     }
                }
                 match commands {
                    Err(lexing::ShellError::UnknownError(string)) => {
                        println!("Minishell: {:?}", string);
                    }
                    Err(lexing::ShellError::PipeAtEnd) => {
                        println!("Minishell: pipe at the end");
                    }
                    Ok(commands) => {
                        execute_pipeline(commands);
                    }
                    _ => {
                        continue;
                    }
                }
            }
            Err(_) => {
                if running.load(Ordering::SeqCst) {
                    continue;
                }
                break;
            }
        }
    }
}
