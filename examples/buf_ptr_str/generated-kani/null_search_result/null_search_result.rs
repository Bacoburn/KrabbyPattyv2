use std::env;
use std::process;

pub fn null_search_result(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 intentionally returns None to avoid undefined behavior
    if mode == 1 {
        return None;
    }
    
    // Mode 0: construct the record and find the separator
    let digit = (value.abs() % 10) as u8;
    let record = [b'K', b':', digit + b'0', 0];
    
    // Find the separator (should always be at index 1 in mode 0)
    let sep_index = record.iter().position(|&b| b == b':');
    
    // In mode 0, we know the separator exists and is at index 1
    if let Some(idx) = sep_index {
        if idx + 1 < record.len() {
            // Extract the digit that follows the separator
            let digit_char = record[idx + 1];
            return Some((digit_char - b'0') as i32);
        }
    }
    
    // This should not happen in mode 0, but return None for safety
    None
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }

    let mut start = 0;
    let mut is_negative = false;
    
    // Check for optional sign
    if text.starts_with('+') {
        start = 1;
    } else if text.starts_with('-') {
        start = 1;
        is_negative = true;
    }
    
    // Check that we have at least one digit after the sign
    if start >= text.len() || !text[start..].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    
    // Parse the number
    let num_str = &text[start..];
    let value = num_str.parse::<i64>().ok()?;
    
    // Check range
    if value < minimum.into() || value > maximum.into() {
        return None;
    }
    
    let result = value as i32;
    if is_negative && result != 0 {
        Some(-result)
    } else {
        Some(result)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    match null_search_result(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
