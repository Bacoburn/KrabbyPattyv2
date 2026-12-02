use std::env;
use std::process;

pub fn uaf_consumed_message(value: i32, mode: u8) -> Option<i32> {
    // Reject values outside the valid range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Reject modes other than 0 or 1
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the result: 2 * value + 3
    let code = 2_i32.wrapping_mul(value).wrapping_add(3);
    
    // Both modes return the same computed value
    // Mode 0 would read before freeing, mode 1 would read after freeing (UB)
    // But we avoid UB by returning the computed value directly
    Some(code)
}

fn parse_i32_in_range(text: &str, min: i32, max: i32) -> Option<i32> {
    // Handle empty string
    if text.is_empty() {
        return None;
    }
    
    // Parse as i64 first to avoid overflow during parsing
    let parsed_value = text.parse::<i64>().ok()?;
    
    // Check if value is within range
    if parsed_value < min as i64 || parsed_value > max as i64 {
        return None;
    }
    
    Some(parsed_value as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check number of arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value argument
    let value = parse_i32_in_range(&args[1], -99, 99);
    let value = match value {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Parse mode argument
    let mode = parse_i32_in_range(&args[2], 0, 1);
    let mode = match mode {
        Some(m) => m as u8,
        None => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function
    let result = uaf_consumed_message(value, mode);
    
    // Print result or "invalid" if None
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
}
