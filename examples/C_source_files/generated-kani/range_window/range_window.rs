use std::io::Read;
use std::io::Write;

pub fn sample_window(start: i64, count: i64) -> Option<&'static [i32]> {
    const SAMPLES: [i32; 6] = [10, 20, 30, 40, 50, 60];
    let len = SAMPLES.len() as i64;
    
    if start < 0 || count < 0 || start > len || count > len - start {
        return None;
    }
    
    let start_usize = start as usize;
    let end_usize = start_usize + count as usize;
    
    Some(&SAMPLES[start_usize..end_usize])
}

fn main() {
    let mut input = String::new();
    match std::io::stdin().read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => return,
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.len() < 2 {
        return;
    }

    let start: i64 = match tokens[0].parse() {
        Ok(v) => v,
        Err(_) => return,
    };
    let count: i64 = match tokens[1].parse() {
        Ok(v) => v,
        Err(_) => return,
    };

    match sample_window(start, count) {
        Some(slice) => {
            let mut output = String::new();
            for (i, val) in slice.iter().enumerate() {
                if i > 0 {
                    output.push(' ');
                }
                output.push_str(&val.to_string());
            }
            output.push('\n');
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(output.as_bytes());
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            let _ = handle.write_all(b"invalid\n");
        }
    }
}
