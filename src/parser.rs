use crate::error::ScriptError;
use crate::opcode::{Instruction, Opcode};
use crate::script_num::encode_script_num;

pub fn parse_script(source: &str) -> Result<Vec<Instruction>, ScriptError> {
    let mut instructions = Vec::new();

    for (line_no, line) in source.lines().enumerate() {
        let clean = strip_comments(line);
        if clean.trim().is_empty() {
            continue;
        }

        for token in clean.split_whitespace() {
            let instruction = parse_token(token).map_err(|e| match e {
                ScriptError::Parse(msg) => {
                    ScriptError::Parse(format!("line {}: {}", line_no + 1, msg))
                }
                other => other,
            })?;
            instructions.push(instruction);
        }
    }

    Ok(instructions)
}

fn strip_comments(line: &str) -> &str {
    let hash = line.find('#');
    let slash = line.find("//");
    match (hash, slash) {
        (Some(h), Some(s)) => {
            let idx = h.min(s);
            &line[..idx]
        }
        (Some(h), None) => &line[..h],
        (None, Some(s)) => &line[..s],
        (None, None) => line,
    }
}

fn parse_token(token: &str) -> Result<Instruction, ScriptError> {
    if token.starts_with("OP_") {
        return Ok(Instruction::Op(Opcode::from_str(token)?));
    }

    let data = parse_data_token(token)?;
    Ok(Instruction::Push(data))
}

pub fn parse_data_token(token: &str) -> Result<Vec<u8>, ScriptError> {
    if token == "0" || token.eq_ignore_ascii_case("OP_0") || token.eq_ignore_ascii_case("OP_FALSE")
    {
        return Ok(Vec::new());
    }
    if token == "1" || token.eq_ignore_ascii_case("OP_1") || token.eq_ignore_ascii_case("OP_TRUE")
    {
        return Ok(encode_script_num(1));
    }
    if token == "-1" || token.eq_ignore_ascii_case("OP_1NEGATE") {
        return Ok(encode_script_num(-1));
    }
    if token.starts_with("OP_") {
        return Err(ScriptError::Parse(format!(
            "token '{}' is an opcode, expected data token",
            token
        )));
    }

    if let Some(hex_text) = token.strip_prefix("0x").or_else(|| token.strip_prefix("0X")) {
        if hex_text.is_empty() {
            return Err(ScriptError::Parse(
                "hex push token cannot be empty after 0x prefix".to_string(),
            ));
        }
        if hex_text.len() % 2 != 0 {
            return Err(ScriptError::Parse(format!(
                "hex push token '{}' must have even number of digits",
                token
            )));
        }
        return hex::decode(hex_text)
            .map_err(|e| ScriptError::Parse(format!("invalid hex token '{}': {}", token, e)));
    }

    if token.len() >= 2 && token.starts_with('"') && token.ends_with('"') {
        let content = &token[1..token.len() - 1];
        return Ok(content.as_bytes().to_vec());
    }

    if let Ok(n) = token.parse::<i64>() {
        return Ok(encode_script_num(n));
    }

    Err(ScriptError::Parse(format!(
        "unrecognized token '{}'. expected number, 0x-hex, or quoted string",
        token
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_num::decode_script_num;

    #[test]
    fn parse_hex_and_ints() {
        let source = "1 2 OP_ADD 0x6162";
        let out = parse_script(source).expect("parse");
        assert_eq!(out.len(), 4);
        match &out[0] {
            Instruction::Push(v) => assert_eq!(decode_script_num(v).unwrap(), 1),
            _ => panic!("expected push"),
        }
        match &out[3] {
            Instruction::Push(v) => assert_eq!(v, b"ab"),
            _ => panic!("expected push"),
        }
    }
}
