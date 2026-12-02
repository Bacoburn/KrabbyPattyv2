use std::env;
use std::process;

#[derive(Debug, Clone, Copy)]
struct Pair {
    reading: i32,
    offset: i32,
}

pub fn dangling_compound_literal(value: i32, mode: u8) -> Option<i32> {
    // Check bounds for value and mode
    if value < -99 || value > 99 || mode > 1 {
        return None;
    }

    let stable = Pair {
        reading: value,
        offset: -1,
    };
    
    let selected = if mode == 1 {
        // Mode 1 is repaired to avoid undefined behavior
        Pair {
            reading: value,
            offset: 4,
        }
    } else {
        stable
    };
    
    Some(selected.reading + selected.offset)
}

fn parse_arg(text: &str, minimum: i32, maximum: i32) -> Option<i32> {
    // Check if the string is empty or starts with an invalid character
    if text.is_empty() || 
       (!text.starts_with('+') && !text.starts_with('-') && 
        !('0'..='9').contains(&text.chars().next().unwrap())) {
        return None;
    }

    // Parse the integer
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
    
    // Check that we have exactly 3 arguments (program name + 2 values)
    if args.len() != 3 {
        println!("invalid");
        return;
    }

    // Parse the value and mode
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

    // Call the function
    match dangling_compound_literal(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
