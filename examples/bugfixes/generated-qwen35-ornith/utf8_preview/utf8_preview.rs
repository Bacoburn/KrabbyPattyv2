use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        println!("invalid");
        return ExitCode::SUCCESS;
    }

    // Strip trailing newline characters (\n and \r).
    while let Some(last) = input.chars().last() {
        if last == '\n' || last == '\r' {
            input.pop();
        } else {
            break;
        }
    }

    // Process up to the first two Unicode scalar values.
    let mut output = String::new();
    let mut count = 0usize;

    let mut chars = input.chars().peekable();
    while count < 2 {
        match chars.next() {
            Some(c) => {
                let mut buffer = [0u8; 4];
                let encoded = c.encode_utf8(&mut buffer);
                for byte in encoded.as_bytes() {
                    output.push_str(&format!("{:02x}", byte));
                }
                count += 1;
            }
            None => break,
        }
    }

    println!("{}", output);
    ExitCode::SUCCESS
}
