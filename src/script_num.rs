use crate::error::ScriptError;

pub fn decode_script_num(data: &[u8]) -> Result<i64, ScriptError> {
    if data.is_empty() {
        return Ok(0);
    }
    if data.len() > 8 {
        return Err(ScriptError::Runtime(
            "script number too large for i64 (max 8 bytes)".to_string(),
        ));
    }

    let mut result: i64 = 0;
    for (i, b) in data.iter().enumerate() {
        result |= (*b as i64) << (8 * i);
    }

    let last = data[data.len() - 1];
    if last & 0x80 != 0 {
        let mask = !((0x80_i64) << (8 * (data.len() - 1)));
        let value = result & mask;
        Ok(-value)
    } else {
        Ok(result)
    }
}

pub fn encode_script_num(value: i64) -> Vec<u8> {
    if value == 0 {
        return Vec::new();
    }

    let negative = value < 0;
    let mut abs = value.unsigned_abs();
    let mut out = Vec::new();
    while abs > 0 {
        out.push((abs & 0xff) as u8);
        abs >>= 8;
    }

    if let Some(last) = out.last().copied() {
        if last & 0x80 != 0 {
            out.push(if negative { 0x80 } else { 0x00 });
        } else if negative {
            let idx = out.len() - 1;
            out[idx] |= 0x80;
        }
    }

    out
}

pub fn cast_to_bool(data: &[u8]) -> bool {
    for (i, byte) in data.iter().enumerate() {
        if *byte != 0 {
            if i == data.len() - 1 && *byte == 0x80 {
                return false;
            }
            return true;
        }
    }
    false
}
