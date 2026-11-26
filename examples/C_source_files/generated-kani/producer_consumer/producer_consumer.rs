use std::io::Read;
use std::sync::mpsc;
use std::thread;

pub fn next_item(sent: usize, count: usize) -> Option<usize> {
    if sent < count {
        Some(sent + 1)
    } else {
        None
    }
}

fn main() {
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .unwrap_or(0);

    // Parse integer from input, matching C's scanf("%4d", &count) behavior
    // scanf("%4d") reads at most 4 digits, so we need to parse accordingly
    let count = parse_count(&input);

    match count {
        Some(c) if c >= 0 && c <= 100 => {
            let count = c as usize;
            let (tx, rx) = mpsc::sync_channel::<usize>(4);

            let handle = thread::spawn(move || {
                let mut sent = 0usize;
                loop {
                    match next_item(sent, count) {
                        Some(item) => {
                            // Send item through the bounded channel
                            tx.send(item).ok();
                            sent += 1;
                        }
                        None => break,
                    }
                }
            });

            // Consume count items from the channel
            let mut parts: Vec<String> = Vec::new();
            for _ in 0..count {
                if let Ok(item) = rx.recv() {
                    parts.push(item.to_string());
                }
            }

            print!("{}\n", parts.join(" "));

            if let Err(_) = handle.join() {
                eprint!("worker failed\n");
                std::process::exit(1);
            }
        }
        _ => {
            println!("invalid");
        }
    }
}

fn parse_count(input: &[u8]) -> Option<i64> {
    // Trim leading whitespace
    let mut start = 0;
    while start < input.len() && (input[start] as char).is_ascii_whitespace() {
        start += 1;
    }

    if start >= input.len() {
        return None;
    }

    // Check for sign
    let mut pos = start;
    let mut negative = false;
    if input[pos] == b'-' {
        negative = true;
        pos += 1;
    } else if input[pos] == b'+' {
        pos += 1;
    }

    if pos >= input.len() {
        return None;
    }

    // C's scanf("%4d") reads at most 4 digits
    // We need to read up to 4 digits
    let mut value: i64 = 0;
    let mut digit_count = 0;
    while pos < input.len() && digit_count < 4 {
        let c = input[pos];
        if c.is_ascii_digit() {
            value = value * 10 + (c - b'0') as i64;
            pos += 1;
            digit_count += 1;
        } else {
            break;
        }
    }

    if digit_count == 0 {
        return None;
    }

    if negative {
        Some(-value)
    } else {
        Some(value)
    }
}
