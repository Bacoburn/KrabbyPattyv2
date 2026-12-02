use std::env;
use std::process;

pub fn conv_unsigned_to_signed(value: i32, mode: u8) -> Option<i32> {
    // Guard check: value must be in [-99, 99] and mode must be 0 or 1
    if value < -99 || value > 99 || (mode != 0 && mode != 1) {
        return None;
    }
    
    // Mode 0 returns the absolute value
    if mode == 0 {
        Some(value.abs())
    } else {
        // Mode 1 returns None as per contract
        None
    }
}

fn parse_arg(s: &str, min: i32, max: i32) -> Option<i32> {
    // Parse the string as an i64 first to handle potential overflow
    let parsed = s.parse::<i64>().ok()?;
    
    // Check if the value is within range
    if parsed < min.into() || parsed > max.into() {
        return None;
    }
    
    // Convert to i32 (this will succeed since we've checked the bounds)
    Some(parsed as i32)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value and mode
    let value = parse_arg(&args[1], -99, 99);
    let mode = parse_arg(&args[2], 0, 1);
    
    // Check if parsing succeeded
    if value.is_none() || mode.is_none() {
        println!("invalid");
        return;
    }
    
    let value = value.unwrap();
    let mode = mode.unwrap() as u8; // Safe cast since we checked range
    
    // Call the helper function
    match conv_unsigned_to_signed(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid conversion"),
    }
}
