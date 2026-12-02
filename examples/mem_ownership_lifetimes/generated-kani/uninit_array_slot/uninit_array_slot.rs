use std::env;
use std::process;

pub fn uninit_array_slot(value: i32, mode: u8) -> Option<i32> {
    // Check value bounds
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode bounds
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Initialize array with Option<i32> to avoid uninitialized reads
    let mut readings: [Option<i32>; 3] = [None, None, None];
    
    // Mode 0: initialize the slot that will be read
    readings[0] = Some(value + 9);
    
    // Mode 1: represents an empty slot (undefined behavior in C, but we return None)
    // We still initialize all slots to satisfy Rust's requirements
    readings[1] = None;
    
    // Initialize the third slot as in the original C code
    readings[2] = Some(0);
    
    // For mode 0, return the initialized value
    if mode == 0 {
        return readings[0];
    }
    
    // For mode 1, return None as per contract repair
    None
}

fn parse_int(text: &str, min: i32, max: i32) -> Option<i32> {
    // Check for empty string
    if text.is_empty() {
        return None;
    }
    
    // Check first character
    let first_char = text.chars().next().unwrap();
    if !(first_char == '+' || first_char == '-' || ('0'..='9').contains(&first_char)) {
        return None;
    }
    
    // Parse using from_str_radix which doesn't accept whitespace
    match i32::from_str_radix(text, 10) {
        Ok(value) => {
            if value >= min && value <= max {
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
    
    // Parse value
    let value = match parse_int(&args[1], -99, 99) {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode
    let mode = match parse_int(&args[2], 0, 1) {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function
    match uninit_array_slot(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
