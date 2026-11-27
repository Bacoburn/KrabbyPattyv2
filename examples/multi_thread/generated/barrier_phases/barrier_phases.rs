#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

use std::io::{self, BufRead, Write};

pub fn compute(input: u8) -> Vec<i64> {
    let state = sync::Arc::new(sync::Mutex::new((0i64, 0u8)));
    let condvar = sync::Arc::new(sync::Condvar::new());
    let mut handles = Vec::new();

    for id in 0..2u8 {
        let state_clone = sync::Arc::clone(&state);
        let cv_clone = sync::Arc::clone(&condvar);
        let handle = thread::spawn(move || {
            let mut guard = state_clone.lock().unwrap();
            let (total, count) = *guard;
            let contribution = (input as i64) + (id as i64);
            guard.0 = total + contribution;
            guard.1 = count + 1;
            while guard.1 < 2 {
                guard = cv_clone.wait(guard).unwrap();
            }
            let seen = guard.0;
            cv_clone.notify_all();
            seen
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        let val = handle.join().unwrap();
        results.push(val);
    }
    results
}

fn main() {
    let stdin = io::stdin();
    let mut line = String::new();
    match stdin.lock().read_line(&mut line) {
        Ok(_) => {}
        Err(_) => {
            let mut stdout = io::stdout();
            let _ = writeln!(stdout, "invalid");
            return;
        }
    }

    let trimmed = line.trim();
    let parsed = match trimmed.parse::<i64>() {
        Ok(v) if v >= 0 && v <= 8 => v as u8,
        _ => {
            let mut stdout = io::stdout();
            let _ = writeln!(stdout, "invalid");
            return;
        }
    };

    let results = compute(parsed);
    let mut stdout = io::stdout();
    let _ = write!(stdout, "{} {}", results[0], results[1]);
    let _ = writeln!(stdout);
}
