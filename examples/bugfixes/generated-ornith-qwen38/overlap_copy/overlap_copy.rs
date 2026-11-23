use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();

    let token = input.split_whitespace().next().unwrap_or("").trim();

    // Validate range: must be an integer in [-1e9, 1e9]
    let shift: i64 = match token.parse::<i64>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    if shift < -1_000_000_000 || shift > 1_000_000_000 {
        println!("invalid");
        return;
    }

    // For actual copying, only shift in {0, 1, 2} is valid
    if shift < 0 || shift > 2 {
        println!("invalid");
        return;
    }

    let shift_us = shift as usize;
    let mut bytes: [u8; 5] = [1, 2, 3, 4, 5];

    // Save the first three bytes before mutation to handle overlap correctly
    let orig = [bytes[0], bytes[1], bytes[2]];

    // Copy the original first three bytes to positions shift, shift+1, shift+2
    for i in 0..3 {
        bytes[shift_us + i] = orig[i];
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    write!(
        handle,
        "{} {} {} {} {}\n",
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]
    )
    .unwrap();
}
