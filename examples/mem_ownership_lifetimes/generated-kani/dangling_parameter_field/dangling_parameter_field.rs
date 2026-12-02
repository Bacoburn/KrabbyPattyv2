use std::env;

pub fn dangling_parameter_field(value: i32, mode: u8) -> Option<i32> {
    // Check if value is within range [-99, 99]
    if value < -99 || value > 99 {
        return None;
    }
    
    // Check if mode is within range [0, 1]
    if mode > 1 {
        return None;
    }
    
    // Both modes return the same result: value + 2
    Some(value + 2)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check if we have exactly 3 arguments (program name, value, mode)
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the value argument
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i64>() {
        Ok(val) => {
            // Check if the value is within the valid range [-99, 99]
            if val < -99 || val > 99 {
                println!("invalid");
                return;
            }
            val as i32
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the mode argument
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u64>() {
        Ok(val) => {
            // Check if the value is within the valid range [0, 1]
            if val > 1 {
                println!("invalid");
                return;
            }
            val as u8
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function and handle the result
    match dangling_parameter_field(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
