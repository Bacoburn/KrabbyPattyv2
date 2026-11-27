use std::io::{self, BufRead, Write};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

struct Queue {
    items: std::collections::VecDeque<i64>,
    closed: bool,
}

struct Shared {
    queue: sync::Mutex<Queue>,
    changed: sync::Condvar,
}

pub fn compute(input: u8) -> Vec<i64> {
    let shared = sync::Arc::new(Shared {
        queue: sync::Mutex::new(Queue {
            items: std::collections::VecDeque::new(),
            closed: false,
        }),
        changed: sync::Condvar::new(),
    });

    let producer_shared = shared.clone();
    let consumer_shared = shared.clone();

    let producer = thread::spawn(move || {
        for i in 1..=input {
            let mut guard = producer_shared.queue.lock().unwrap();
            guard.items.push_back(i.into());
            producer_shared.changed.notify_one();
            drop(guard);
        }
        let mut guard = producer_shared.queue.lock().unwrap();
        guard.closed = true;
        producer_shared.changed.notify_one();
        drop(guard);
    });

    let consumer = thread::spawn(move || {
        let mut count = 0i64;
        let mut sum = 0i64;
        loop {
            let mut guard = consumer_shared.queue.lock().unwrap();
            while guard.items.is_empty() && !guard.closed {
                guard = consumer_shared.changed.wait(guard).unwrap();
            }
            if guard.items.is_empty() && guard.closed {
                break;
            }
            while let Some(item) = guard.items.pop_front() {
                count += 1;
                sum += item;
            }
            drop(guard);
        }
        vec![count, sum]
    });

    // Wait for producer to finish
    if let Err(_) = producer.join() {
        writeln!(io::stderr(), "worker failed").unwrap();
        std::process::exit(1);
    }

    // Wait for consumer to finish and get result
    let result = consumer.join().unwrap();
    result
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
    println!("{} {}", result[0], result[1]);
}
