fn main() {
    use std::io::{self, Read, Write};

    let mut input = String::new();
    match io::stdin().read_to_string(&mut input) {
        Ok(_) => {}
        Err(_) => {
            let _ = writeln!(io::stdout(), "invalid");
            return;
        }
    }

    let trimmed = input.trim();
    // Parse: the C scanf "%3d" reads up to 3 digits, but the key constraint is range 0..=255
    let parsed: Result<i64, _> = trimmed.parse();
    let last: Option<u8> = match parsed {
        Ok(v) if v >= 0 && v <= 255 => Some(v as u8),
        _ => None,
    };

    let stdout = io::stdout();
    let mut handle = stdout.lock();

    match last {
        None => {
            let _ = writeln!(handle, "invalid");
        }
        Some(last) => {
            let stored: [u8; 4] = [0x41, 0x00, 0x42, 0x00];
            let input_tag: [u8; 4] = [0x41, 0x00, last, 0x00];
            let equal = stored.iter().zip(input_tag.iter()).all(|(a, b)| a == b);
            if equal {
                let _ = writeln!(handle, "equal");
            } else {
                let _ = writeln!(handle, "different");
            }
        }
    }
}
