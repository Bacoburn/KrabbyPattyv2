use std::io::{self, BufRead, Write};

pub fn ovf_running_total(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Mode 1 repair - return None for undefined behavior case
    if mode == 1 {
        return None;
    }
    
    // Apply two fixed adjustments using checked arithmetic
    let total = value.checked_add(2)?;
    let result = total.checked_add(3)?;
    
    Some(result)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }
    
    // Check for valid start character
    let mut chars = text.chars();
    let first_char = chars.next().unwrap();
    
    if first_char != '+' && first_char != '-' && (first_char < '0' || first_char > '9') {
        return None;
    }
    
    // Parse the number
    let parsed: i32 = match text.parse() {
        Ok(num) => num,
        Err(_) => return None,
    };
    
    // Check range
    if parsed < minimum || parsed > maximum {
        return None;
    }
    
    Some(parsed)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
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
    
    match ovf_running_total(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("overflow"),
    }
}
