use std::env;
use std::io::{self, Write};

pub fn str_reverse_find_unterminated(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if !(-99..=99).contains(&value) || !(mode == 0 || mode == 1) {
        return None;
    }

    // Mode 1 returns Some(3) as per contract repair
    if mode == 1 {
        return Some(3);
    }

    // Mode 0: construct the record with null terminator
    let record = [
        b'A',
        b':',
        b'0' + (value.abs() % 10) as u8,
        b':',
        0u8, // null terminator for mode 0
    ];

    // Find last colon manually since arrays don't have rposition
    let mut index = 4; // Start from the end
    while index >= 0 {
        if record[index as usize] == b':' {
            return Some(index);
        }
        index -= 1;
    }
    
    None
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    if text.is_empty() {
        return None;
    }

    // Check for valid starting character
    let mut chars = text.chars();
    let first_char = chars.next().unwrap();
    
    if !(first_char == '+' || first_char == '-' || ('0'..='9').contains(&first_char)) {
        return None;
    }

    // Try to parse the integer
    match text.parse::<i32>() {
        Ok(value) => {
            if value >= minimum && value <= maximum {
                Some(value)
            } else {
                None
            }
        },
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }

    // Parse value argument
    let value = match parse_arg(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };

    // Parse mode argument
    let mode = match parse_arg(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };

    // Call the helper function
    match str_reverse_find_unterminated(value, mode) {
        Some(result) => {
            println!("{}", result);
        },
        None => {
            println!("invalid");
        }
    }
}
