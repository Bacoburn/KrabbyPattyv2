use std::io::{self, BufRead};
use std::sync::{Arc, Mutex};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

/// Computes the remaining credits and total successful withdrawals for `credits`
/// distributed among 2 competing workers.
///
/// Precondition: `0 <= credits <= 8`.
pub fn compute(credits: u8) -> Vec<i64> {
    let state = Arc::new(Mutex::new(
        State {
            balance: credits as i64,
            successful: 0,
            n: credits,
        }
    ));
    
    let mut handles = vec![];
    for _ in 0..2 {
        let state_clone = Arc::clone(&state);
        let handle = thread::spawn(move || {
            let mut worker_state = state_clone.lock().unwrap();
            for _ in 0..worker_state.n {
                if worker_state.balance > 0 {
                    worker_state.balance -= 1;
                    worker_state.successful += 1;
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let state = state.lock().unwrap();
    vec![state.balance, state.successful]
}

struct State {
    balance: i64,
    successful: i64,
    n: u8,
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).unwrap();

    let n: i32 = match input.trim().parse() {
        Ok(n) => n,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    if n < 0 || n > 8 {
        println!("invalid");
        return;
    }

    let result = compute(n as u8);
    println!("{} {}", result[0], result[1]);
}
