use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    if input > 8 {
        return vec![-1];
    }

    let state = Arc::new(Mutex::new(State { best: -1i64 }));
    let mut handles = Vec::with_capacity(2);

    for id in 0..2 {
        let state_clone = Arc::clone(&state);
        let handle = thread::spawn(move || {
            let mut current = id as i64;
            let n_i64 = input as i64;
            while current < n_i64 {
                if current % 3 == 1 {
                    let mut guard = state_clone.lock().unwrap();
                    if guard.best == -1 || current < guard.best {
                        guard.best = current;
                    }
                }
                current += 2;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let guard = state.lock().unwrap();
    vec![guard.best]
}

struct State {
    best: i64,
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut input).unwrap();

    let n: u8 = match input.trim().parse() {
        Ok(n) if (0..=8).contains(&n) => n,
        _ => {
            println!("invalid");
            return;
        }
    };

    let result = compute(n);
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    
    for (i, val) in result.iter().enumerate() {
        if i > 0 {
            write!(handle, " ").unwrap();
        }
        writeln!(handle, "{}", val).unwrap();
    }
}
