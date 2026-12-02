use std::env;
use std::process;

pub fn fmt_hex_wide(value: i32, mode: u8) -> Option<u64> {
    // Check bounds for value and mode
    if value < -99 || value > 99 || mode > 1 {
        return None;
    }
    
    // Compute the result
    let base = 0x1_0000_0000_u64;
    let unsigned_abs = value.unsigned_abs() as u64;
    Some(base + unsigned_abs)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }
    
    let mut chars = text.chars();
    let mut sign = 1i32;
    let mut i = 0;
    
    // Check for optional sign
    if let Some(c) = chars.next() {
        if c == '+' {
            i += 1;
        } else if c == '-' {
            sign = -1;
            i += 1;
        }
    }
    
    // Parse digits
    let mut value: i64 = 0;
    for c in chars {
        if !c.is_ascii_digit() {
            return None;
        }
        value = value * 10 + (c as i64 - '0' as i64);
        i += 1;
    }
    
    // Check if we consumed the entire string
    if i != text.len() {
        return None;
    }
    
    let result = sign * value as i32;
    
    if result < minimum || result > maximum {
        return None;
    }
    
    Some(result)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    let value = parse_arg(&args[1], -99, 99);
    let mode = parse_arg(&args[2], 0, 1);
    
    match (value, mode) {
        (Some(v), Some(m)) => {
            if let Some(result) = fmt_hex_wide(v, m as u8) {
                println!("{:016x}", result);
            } else {
                println!("invalid");
            }
        }
        _ => {
            println!("invalid");
        }
    }
}
