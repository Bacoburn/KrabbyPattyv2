fn main() {
    use std::io::Read;

    let mut input = String::new();
    let mut stdin = std::io::stdin();
    if stdin.read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }

    let trimmed = input.trim();

    // Parse as i64 (equivalent to long long)
    let parsed: Option<i64> = trimmed.parse().ok();

    let received = match parsed {
        Some(v) => v,
        None => {
            println!("invalid");
            return;
        }
    };

    // Outer magnitude check: -1_000_000_000 <= received <= 1_000_000_000
    if received < -1_000_000_000i64 || received > 1_000_000_000i64 {
        println!("invalid");
        return;
    }

    // Inner range check: 0 <= received <= 4
    if received < 0 || received > 4 {
        println!("invalid");
        return;
    }

    let buffer: [i64; 4] = [10, 20, 90, 91];
    let n = received as usize;
    let total: i64 = buffer.iter().take(n).sum();

    println!("{}", total);
}
