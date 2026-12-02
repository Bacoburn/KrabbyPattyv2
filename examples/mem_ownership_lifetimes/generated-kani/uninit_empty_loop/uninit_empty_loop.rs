use std::env;
use std::process;

pub fn uninit_empty_loop(value: i32, mode: u8) -> Option<i32> {
    // Return None immediately if mode != 0 or value is out of range
    if mode != 0 || !(-99..=99).contains(&value) {
        return None;
    }
    
    // The loop runs 3 times when mode == 0, so last = value + 2
    Some(value + 2)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check for exactly two arguments
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse the first argument (value)
    let value: i32 = match args[1].parse::<i64>() {
        Ok(v) => {
            if v < -99 || v > 99 {
                println!("invalid");
                return;
            }
            v as i32
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Parse the second argument (mode)
    let mode: u8 = match args[2].parse::<u8>() {
        Ok(m) => {
            if m > 1 {
                println!("invalid");
                return;
            }
            m
        },
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Call the function and handle the result
    match uninit_empty_loop(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
