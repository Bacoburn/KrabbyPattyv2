use std::env;

pub fn double_free_shared_payload(value: i32, mode: u8) -> Option<i32> {
    // Check value range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check mode range [0, 1]
    if mode > 1 {
        return None;
    }
    
    // Both consumers read the same value
    // The result is the sum of two readings
    Some(value + value)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode_raw: i32 = match mode_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Check mode range
    if mode_raw < 0 || mode_raw > 1 {
        println!("invalid");
        return;
    }
    
    let mode = mode_raw as u8;
    
    // Call the function
    match double_free_shared_payload(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
