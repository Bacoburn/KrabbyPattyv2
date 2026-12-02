use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let mut workers = Vec::new();
    for id in 0u8..2 {
        workers.push(thread::spawn(move || reduce_shard(input, id)));
    }
    let mut extrema = None;
    for worker in workers {
        extrema = merge_extrema(extrema, worker.join().unwrap());
    }
    
    match extrema {
        Some((min, max)) => vec![min, max],
        None => vec![],
    }
}

fn reduce_shard(input: u8, id: u8) -> Option<(i64, i64)> {
    let mut local_min = i64::MAX;
    let mut local_max = i64::MIN;
    
    let mut i = id;
    while i < input {
        let value = 5_i64 - 2 * i64::from(i);
        if value < local_min {
            local_min = value;
        }
        if value > local_max {
            local_max = value;
        }
        i += 2;
    }
    
    if local_min == i64::MAX {
        None
    } else {
        Some((local_min, local_max))
    }
}

fn merge_extrema(current: Option<(i64, i64)>, other: Option<(i64, i64)>) -> Option<(i64, i64)> {
    match (current, other) {
        (Some((min1, max1)), Some((min2, max2))) => {
            Some((min1.min(min2), max1.max(max2)))
        }
        (Some(pair), None) | (None, Some(pair)) => Some(pair),
        (None, None) => None,
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    let n: u8 = match input.trim().parse() {
        Ok(n) if n <= 8 => n,
        _ => {
            println!("invalid");
            return;
        }
    };
    
    let result = compute(n);
    
    if result.is_empty() {
        println!();
    } else {
        println!("{} {}", result[0], result[1]);
    }
}
