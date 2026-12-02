use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let n = input as usize;
    
    // Initialize values array with 0..n
    let mut values = [0i64; 8];
    for i in 0..n {
        values[i] = i as i64;
    }
    
    let shared = sync::Arc::new(SharedState { n, values });
    
    // Spawn two workers
    let shared_clone1 = sync::Arc::clone(&shared);
    let handle1 = thread::spawn(move || {
        let state = &*shared_clone1;
        let middle = state.n / 2;
        let start = 0;
        let end = middle;
        
        let mut subtotal: i64 = 0;
        for i in start..end {
            subtotal += state.values[i];
        }
        subtotal
    });
    
    let shared_clone2 = sync::Arc::clone(&shared);
    let handle2 = thread::spawn(move || {
        let state = &*shared_clone2;
        let middle = state.n / 2;
        let start = middle;
        let end = state.n;
        
        let mut subtotal: i64 = 0;
        for i in start..end {
            subtotal += state.values[i];
        }
        subtotal
    });
    
    // Join workers and sum results
    let sum1 = handle1.join().unwrap();
    let sum2 = handle2.join().unwrap();
    let total = sum1 + sum2;
    
    vec![total]
}

struct SharedState {
    n: usize,
    values: [i64; 8],
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).expect("Failed to read input");
    
    let n: u8 = input.trim().parse().unwrap_or_else(|_| {
        println!("invalid");
        return 0;
    });
    
    if n > 8 {
        println!("invalid");
        return;
    }
    
    let result = compute(n);
    println!("{}", result[0]);
}
