use std::io::{self, BufRead, Write};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    if input > 8 {
        panic!("Invalid input");
    }

    let dispenser = sync::Arc::new(sync::atomic::AtomicI64::new(i64::from(input)));
    let results: Vec<sync::Arc<sync::atomic::AtomicI64>> = (0..3)
        .map(|_| sync::Arc::new(sync::atomic::AtomicI64::new(0)))
        .collect();

    let mut handles = Vec::with_capacity(3);
    
    for i in 0..3 {
        let dispenser_clone = sync::Arc::clone(&dispenser);
        let result_slot = sync::Arc::clone(&results[i]);
        
        let handle = thread::spawn(move || {
            let ticket = dispenser_clone.fetch_add(1, sync::atomic::Ordering::Relaxed);
            result_slot.store(ticket, sync::atomic::Ordering::Release);
        });
        
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    let mut tickets: Vec<i64> = results
        .iter()
        .map(|r| r.load(sync::atomic::Ordering::Relaxed))
        .collect();
    
    tickets.sort();
    tickets
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).unwrap();
    
    let n: u8 = match input.trim().parse() {
        Ok(n) if n <= 8 => n,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    let result = compute(n);
    println!("{} {} {}", result[0], result[1], result[2]);
}
