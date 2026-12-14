use std::fmt;

#[derive(Debug)]
pub enum Error {
    Usage(String),
    Io(String),
    Parse { line: usize, detail: String },
    MissingKey(String),
    NotATable(String),
    BadPath(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Usage(text) => write!(f, "usage: {text}"),
            Error::Io(text) => write!(f, "io: {text}"),
            Error::Parse { line, detail } => write!(f, "line {line}: {detail}"),
            Error::MissingKey(key) => write!(f, "missing key {key}"),
            Error::NotATable(key) => write!(f, "{key} is not a table"),
            Error::BadPath(path) => write!(f, "bad key path {path}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub fn exit_code(err: &Error) -> i32 {
    match err {
        Error::Usage(_) => 2,
        Error::BadPath(_) => 2,
        Error::Io(_) => 3,
        Error::Parse { .. } => 4,
        Error::MissingKey(_) => 5,
        Error::NotATable(_) => 5,
    }
}
