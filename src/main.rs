mod error;
mod interpreter;
mod opcode;
mod parser;
mod script_num;
mod util;

use std::env;
use std::fs;
use std::path::PathBuf;

use error::ScriptError;
use interpreter::Interpreter;
use parser::{parse_data_token, parse_script};
use util::format_stack_item;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), ScriptError> {
    let args = env::args().skip(1).collect::<Vec<String>>();
    if args.is_empty() {
        return Err(ScriptError::Usage(usage_text()));
    }

    let mut hex_only = false;
    let mut script_path: Option<String> = None;
    let mut initial_stack: Vec<Vec<u8>> = Vec::new();

    let mut i = 0usize;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--hex-only" {
            hex_only = true;
        } else if arg == "--stack" {
            let value = args.get(i + 1).ok_or_else(|| {
                ScriptError::Usage("missing value after --stack".to_string())
            })?;
            let parsed = parse_data_token(value).map_err(|e| {
                ScriptError::Usage(format!("invalid --stack value '{}': {}", value, e))
            })?;
            initial_stack.push(parsed);
            i += 1;
        } else if let Some(value) = arg.strip_prefix("--stack=") {
            let parsed = parse_data_token(value).map_err(|e| {
                ScriptError::Usage(format!("invalid --stack value '{}': {}", value, e))
            })?;
            initial_stack.push(parsed);
        } else if arg.starts_with('-') {
            return Err(ScriptError::Usage(format!(
                "unknown option '{}'\n\n{}",
                arg,
                usage_text()
            )));
        } else if script_path.is_none() {
            script_path = Some(arg.clone());
        } else {
            return Err(ScriptError::Usage(usage_text()));
        }
        i += 1;
    }

    let script_path = script_path.ok_or_else(|| ScriptError::Usage(usage_text()))?;
    let path = PathBuf::from(script_path);
    let source = fs::read_to_string(&path).map_err(|e| {
        ScriptError::Io(format!(
            "failed to read script file '{}': {}",
            path.display(),
            e
        ))
    })?;

    let instructions = parse_script(&source)?;
    let mut interpreter = Interpreter::new();
    for item in initial_stack {
        interpreter.push_stack_item(item);
    }
    interpreter.execute(&instructions)?;

    println!("Final stack (top item printed last):");
    if interpreter.stack().is_empty() {
        println!("  <empty>");
        return Ok(());
    }

    for (idx, item) in interpreter.stack().iter().enumerate() {
        if hex_only {
            println!("  [{}] {}", idx, hex::encode(item));
        } else {
            println!("  [{}] {}", idx, format_stack_item(item));
        }
    }

    Ok(())
}

fn usage_text() -> String {
    "Usage: btc-script-interpreter <script-file> [--hex-only] [--stack <data-token>]...\n\
     Data tokens for --stack: decimal numbers, 0x hex blobs, or quoted strings"
        .to_string()
}
