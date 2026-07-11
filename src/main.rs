
#[allow(unused_imports)]
use std::io::{self, Write};
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf, str::FromStr};

const PATH: &str = "PATH";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Exit,
    NewLine,
    Type(Command),
    Echo(Command),
    Unknown(String),
    Exec(Command),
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
}

impl Command {
    pub fn new(command: String, args: Vec<String>) -> Command {
        Command { command, args }
    }
}

pub fn command_is_in_path(command: &str) -> Result<String, anyhow::Error> {
    let paths = env::var(PATH).unwrap();
    let command = PathBuf::from(command);
    for mut path in env::split_paths(&paths) {
        path.push(&command);
        if path.exists()
            && let Ok(metadata) = fs::metadata(&path)
            && metadata.permissions().mode() & 0o111 != 0
        {
            return Ok(path.to_string_lossy().into_owned());
        }
    }
    Err(anyhow::anyhow!("error"))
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
