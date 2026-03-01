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
use parser::parse_script;
use util::format_stack_item;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), ScriptError> {
    let mut args = env::args().skip(1).collect::<Vec<String>>();
    if args.is_empty() {
        return Err(ScriptError::Usage(
            "Usage: btc-script-interpreter <script-file> [--hex-only]".to_string(),
        ));
    }

    let hex_only = args.iter().any(|a| a == "--hex-only");
    args.retain(|a| a != "--hex-only");

    if args.len() != 1 {
        return Err(ScriptError::Usage(
            "Usage: btc-script-interpreter <script-file> [--hex-only]".to_string(),
        ));
    }

    let path = PathBuf::from(&args[0]);
    let source = fs::read_to_string(&path).map_err(|e| {
        ScriptError::Io(format!(
            "failed to read script file '{}': {}",
            path.display(),
            e
        ))
    })?;

    let instructions = parse_script(&source)?;
    let mut interpreter = Interpreter::new();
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
