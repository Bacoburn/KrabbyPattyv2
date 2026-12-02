use std::env;
use std::process;

pub fn str_parse_fixed_digits(value: i32, mode: u8) -> Option<i32> {
    // Validate input ranges
    if value < -99 || value > 99 {
        return None;
    }
    
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute the result as specified
    let abs_value = value.abs() as i32;
    let remainder = abs_value % 90;
    let result = 10 + remainder;
    
    Some(result)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly 2 arguments (excluding program name)
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    // Parse the value argument
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Parse the mode argument
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => {
            if v > 1 {
                println!("invalid");
                process::exit(0);
            }
            v
        },
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    // Validate ranges
    if value < -99 || value > 99 {
        println!("invalid");
        process::exit(0);
    }
    
    // Call the helper function
    match str_parse_fixed_digits(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
