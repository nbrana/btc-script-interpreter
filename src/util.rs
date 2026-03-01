use crate::script_num::decode_script_num;

pub fn format_stack_item(item: &[u8]) -> String {
    if item.is_empty() {
        return "0 (empty vector) [hex=]".to_string();
    }

    let as_ascii = std::str::from_utf8(item)
        .ok()
        .filter(|s| s.chars().all(|c| !c.is_control()))
        .map(|s| format!("\"{}\"", s));
    let as_num = decode_script_num(item).ok().map(|n| n.to_string());
    let as_hex = hex::encode(item);

    match (as_ascii, as_num) {
        (Some(s), Some(n)) => format!("{s} / {n} [hex={as_hex}]"),
        (Some(s), None) => format!("{s} [hex={as_hex}]"),
        (None, Some(n)) => format!("{n} [hex={as_hex}]"),
        (None, None) => format!("0x{as_hex}"),
    }
}
