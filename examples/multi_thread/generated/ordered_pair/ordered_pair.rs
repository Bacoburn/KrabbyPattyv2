use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let n = input as i64;
    
    let left_lock = sync::Arc::new(sync::Mutex::new(n));
    let right_lock = sync::Arc::new(sync::Mutex::new(2 * n));
    
    let mut handles = vec![];
    
    for id in 0..2 {
        let left_clone = sync::Arc::clone(&left_lock);
        let right_clone = sync::Arc::clone(&right_lock);
        
        let handle = thread::spawn(move || {
            let add_left = id as i64 + 1;
            let add_right = 2 - id as i64;
            
            for _ in 0..n {
                // Acquire locks in fixed order: left then right
                let mut left_guard = left_clone.lock().unwrap();
                let mut right_guard = right_clone.lock().unwrap();
                
                *left_guard += add_left;
                *right_guard += add_right;
            }
        });
        
        handles.push(handle);
    }
    
    // Join all threads
    for handle in handles {
        handle.join().unwrap();
    }
    
    // Read final values
    let left_val = *left_lock.lock().unwrap();
    let right_val = *right_lock.lock().unwrap();
    
    vec![left_val, right_val]
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).expect("Failed to read input");
    
    let n: u8 = input.trim().parse().unwrap_or_else(|_| {
        println!("invalid");
        std::process::exit(0);
    });
    
    if n > 8 {
        println!("invalid");
        return;
    }
    
    let result = compute(n);
    println!("{} {}", result[0], result[1]);
}
