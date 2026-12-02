use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let shared = sync::Arc::new(sync::Mutex::new(SharedState { n: input, total: 0 }));
    
    let state1 = shared.clone();
    let h1 = thread::spawn(move || {
        worker_loop(state1, 0);
    });
    
    let state2 = shared.clone();
    let h2 = thread::spawn(move || {
        worker_loop(state2, 1);
    });
    
    h1.join().expect("worker 0 panicked");
    h2.join().expect("worker 1 panicked");
    
    let final_total = shared.lock().unwrap().total;
    vec![final_total]
}

struct SharedState {
    n: u8,
    total: i64,
}

fn worker_loop(state: sync::Arc<sync::Mutex<SharedState>>, id: u8) {
    let limit = {
        let s = state.lock().unwrap();
        s.n
    };
    
    for i in 1..=limit {
        let mut guard = state.lock().unwrap();
        guard.total += (i as i64) * ((id + 1) as i64);
    }
}

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();
    stdin.read_line(&mut input).expect("Failed to read input");
    
    let n: u8 = match input.trim().parse() {
        Ok(n) if n <= 8 => n,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    let result = compute(n);
    println!("{}", result[0]);
}
