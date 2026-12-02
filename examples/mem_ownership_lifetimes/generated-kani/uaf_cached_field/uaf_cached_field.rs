use std::env;
use std::io::{self, Write};
use std::process;

pub fn uaf_cached_field(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode > 1 {
        return None;
    }
    Some(value * 3)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    let value = match args[1].parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    let mode = match args[2].parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    match uaf_cached_field(value, mode) {
        Some(score) => println!("{}", score),
        None => println!("invalid"),
    }
}
