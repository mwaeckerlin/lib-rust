/// Parses a CSS colour written as six hexadecimal RGB digits following `#`.
pub fn parse_hex_rgb(value: &str) -> Option<u32> {
    let rgb = value.strip_prefix('#')?;
    if rgb.len() != 6 || !rgb.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(rgb, 16).ok()
}
