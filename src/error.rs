use std::fmt;

#[derive(Debug, Clone)]
pub enum ScriptError {
    Usage(String),
    Io(String),
    Parse(String),
    Runtime(String),
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScriptError::Usage(msg) => write!(f, "{msg}"),
            ScriptError::Io(msg) => write!(f, "{msg}"),
            ScriptError::Parse(msg) => write!(f, "{msg}"),
            ScriptError::Runtime(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for ScriptError {}
