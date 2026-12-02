use std::sync::{Arc, Mutex, Once};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::io::{self, BufRead};

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let cache = Arc::new(Mutex::new(None));
    let count = Arc::new(AtomicUsize::new(0));
    let once = Arc::new(Once::new());
    
    let input_val = input as i64;
    let computed_cache_value = 5 + input_val * input_val;
    
    let mut handles = vec![];
    
    for _ in 0..2 {
        let c_clone = cache.clone();
        let o_clone = once.clone();
        let cnt_clone = count.clone();
        
        let cached_val = computed_cache_value;
        
        handles.push(thread::spawn(move || {
            o_clone.call_once(|| {
                let mut guard = c_clone.lock().unwrap();
                *guard = Some(cached_val);
                
                cnt_clone.fetch_add(1, Ordering::SeqCst);
            });
            
            let final_val = *c_clone.lock().unwrap().as_ref().unwrap();
            final_val
        }));
    }
    
    let val0 = handles.remove(0).join().unwrap();
    let val1 = handles.remove(0).join().unwrap();
    let init_count = count.load(Ordering::SeqCst) as i64;
    
    vec![val0, val1, init_count]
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
