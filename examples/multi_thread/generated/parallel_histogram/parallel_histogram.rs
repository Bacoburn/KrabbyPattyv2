use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    if input > 8 {
        return vec![];
    }
    
    let n = input as usize;
    let handles: Vec<_> = (0..2)
        .map(|id| {
            thread::spawn(move || {
                let mut bins = [0i64; 3];
                let mut i = id;
                while i < n {
                    bins[i % 3] += 1;
                    i += 2;
                }
                bins
            })
        })
        .collect();
    
    let results: Vec<_> = handles.into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    
    let mut total_bins = [0i64; 3];
    for bins in results {
        for i in 0..3 {
            total_bins[i] += bins[i];
        }
    }
    
    vec![total_bins[0], total_bins[1], total_bins[2]]
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).unwrap();
    
    let n: i32 = input.trim().parse().unwrap_or(-1);
    if n < 0 || n > 8 {
        println!("invalid");
        return;
    }
    
    let result = compute(n as u8);
    if result.is_empty() {
        // This case should not happen with valid CLI input
        println!("invalid");
        return;
    }
    
    println!("{} {} {}", result[0], result[1], result[2]);
}
