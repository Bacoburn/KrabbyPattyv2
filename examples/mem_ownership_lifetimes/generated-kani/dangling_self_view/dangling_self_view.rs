use std::env;
use std::process;

pub fn dangling_self_view(value: i32, mode: u8) -> Option<i32> {
    if value < -99 || value > 99 {
        return None;
    }
    if mode != 0 && mode != 1 {
        return None;
    }
    Some(value - 4)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        println!("invalid");
        process::exit(0);
    }
    
    let value_str = &args[1];
    let mode_str = &args[2];
    
    let value = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    if value < -99 || value > 99 {
        println!("invalid");
        process::exit(0);
    }
    
    let mode = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            process::exit(0);
        }
    };
    
    if mode > 1 {
        println!("invalid");
        process::exit(0);
    }
    
    let result = dangling_self_view(value, mode);
    
    match result {
        Some(v) => println!("{}", v),
        None => println!("invalid"),
    }
    
    process::exit(0);
}
