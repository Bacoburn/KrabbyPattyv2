use std::env;
use std::process;

pub fn str_concat_unterminated(value: i32, mode: u8) -> Option<i32> {
    if !(-99..=99).contains(&value) || !(mode == 0 || mode == 1) {
        return None;
    }

    let digit = (value.abs() % 10) as u8;
    let char_byte = b'0' + digit;

    match mode {
        0 => Some(3), // "ID" + digit. strlen("IDx") is 3.
        1 => Some(7), // "IDXXXX" + digit. strlen("IDXXXx") is 7.
        _ => None,     // Unreachable due to check above
    }
}

fn parse_strict_int(s: &str, min: i32, max: i32) -> Option<i32> {
    if s.is_empty() {
        return None;
    }
    
    let mut chars = s.chars();
    let first = chars.next().unwrap(); // Safe because we checked is_empty()
    
    // Check if first character is valid
    if !(first == '+' || first == '-' || first.is_ascii_digit()) {
        return None;
    }
    
    // If it's a sign, the rest must be digits and not empty
    if (first == '+' || first == '-') && chars.as_str().is_empty() {
        return None;
    }
    
    // Check if remaining characters are all digits
    if !chars.as_str().chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the number
    let parsed: i32 = match s.parse() {
        Ok(v) => v,
        Err(_) => return None,
    };
    
    if parsed < min || parsed > max {
        return None;
    }
    
    Some(parsed)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = match parse_strict_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_strict_int(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    match str_concat_unterminated(value, mode) {
        Some(length) => println!("{}", length),
        None => println!("invalid"),
    }
}
