#[allow(unused_imports)]
use std::io::{self, Write};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Exit,
    NewLine,
    Type(Command),
    Echo(Command),
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandParseError;

impl FromStr for Cmd {
    type Err = CommandParseError;

    fn from_str(raw_command: &str) -> Result<Self, Self::Err> {
        let command: Vec<&str> = raw_command.trim().split(' ').collect();
        let args = command[1..]
            .iter()
            .map(|cmd| cmd.to_owned().to_owned())
            .collect();

        let command = command[0];
        match command {
            "" => Ok(Cmd::NewLine),
            "exit" => Ok(Cmd::Exit),
            "type" => Ok(Cmd::Type(Command::new(command.to_owned(), args))),
            "echo" => Ok(Cmd::Echo(Command::new(command.to_owned(), args))),
            _ => Ok(Cmd::Unknown(format!(
                "{}: command not found",
                command.to_owned()
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Command {
    pub command: String,
    pub args: Vec<String>,
    pub dirs: Option<Vec<String>>,
}

impl Command {
    pub fn new(command: String, args: Vec<String>) -> Command {
        Command {
            command,
            args,
            dirs: None,
        }
    }
}

fn main() -> anyhow::Result<()> {
    let builtin = ["exit", "type", "echo"];
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).expect("");
        let command = command.trim().to_string();

        match Cmd::from_str(&command) {
            Ok(cmd) => match cmd {
                Cmd::Exit => break,
                Cmd::NewLine => continue,
                Cmd::Echo(command) => {
                    println!("{}", command.args.join(" "))
                }
                Cmd::Type(command) => {
                    if builtin.contains(&command.args[0].as_str()) {
                        println!("{} is a shell builtin", command.args[0])
                    } else {
                        println!("{}: not found", command.args[0]);
                    }
                }
                Cmd::Unknown(msg) => println!("{}", msg),
            },
            Err(_) => break,
        }
    }
    Ok(())
}
