mod error;
mod toml;

#[cfg(test)]
mod tests;

use std::process::ExitCode;

use error::{exit_code, Error};
use toml::Value;

const HELP: &str = "tomread <file.toml> <key.path> [key.path ...]\n       --types  print value and type\n       --list   print top level keys";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            eprintln!("tomread: {err}");
            ExitCode::from(exit_code(&err) as u8)
        }
    }
}

fn run(args: &[String]) -> Result<i32, Error> {
    let mut show_types = false;
    let mut list_keys = false;
    let mut rest: Vec<&String> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--types" => show_types = true,
            "--list" => list_keys = true,
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(0);
            }
            flag if flag.starts_with('-') => {
                return Err(Error::Usage(format!("unknown flag {flag}")));
            }
            _ => rest.push(arg),
        }
    }
    let file = rest.first().ok_or_else(|| Error::Usage(HELP.to_string()))?;
    let text = std::fs::read_to_string(file.as_str())
        .map_err(|err| Error::Io(format!("{file}: {err}")))?;
    let root = toml::parse(&text)?;
    if list_keys {
        if let Value::Table(map) = &root {
            for name in map.keys() {
                println!("{name}");
            }
        }
        return Ok(0);
    }
    let keys = &rest[1..];
    if keys.is_empty() {
        return Err(Error::Usage(HELP.to_string()));
    }
    for key in keys {
        let path = toml::split_path(key.as_str())?;
        let value = toml::lookup(&root, &path)?;
        if show_types {
            println!("{}\t{}", value.render(), value.type_name());
        } else {
            println!("{}", value.render());
        }
    }
    Ok(0)
}
