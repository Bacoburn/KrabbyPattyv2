use std::io::{self, Read};

fn main() -> io::Result<()> {
    const SAMPLES: [i32; 6] = [10, 20, 30, 40, 50, 60];
    const LENGTH: i64 = SAMPLES.len() as i64;

    // Parse exactly two whitespace-separated integers from stdin.
    // Any malformed or missing input is reported as "invalid".
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let mut tokens = input.split_whitespace();
    let start: i64 = match tokens.next() {
        Some(value) => value.parse().unwrap_or(i64::MIN),
        None => i64::MIN,
    };
    let count: i64 = match tokens.next() {
        Some(value) => value.parse().unwrap_or(i64::MIN),
        None => i64::MIN,
    };

    // Mirror the C validation exactly, all in i64:
    //   * both integers must parse successfully,
    //   * start >= 0, start <= length,
    //   * count >= 0, count <= length - start.
    if start < 0 || start > LENGTH || count < 0 || count > LENGTH - start {
        print!("invalid\n");
        return Ok(());
    }

    // Safe to narrow now: validation guarantees these fit in usize.
    let start = start as usize;
    let count = count as usize;

    for i in 0..count {
        let index = start + i;
        // Bounds are guaranteed by the validation above, so this is safe.
        print!("{}{}", if i == 0 { "" } else { " " }, SAMPLES[index]);
    }
    println!();

    Ok(())
}
