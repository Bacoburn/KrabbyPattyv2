use std::io;

fn main() {
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let trimmed = input.trim();

    // Parse the integer strictly.
    let index: i64 = match trimmed.parse::<i64>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    // Range check: must be in [-1_000_000_000, 1_000_000_000].
    if index < -1_000_000_000i64 || index > 1_000_000_000i64 {
        println!("invalid");
        return;
    }

    // Published slots: exactly three entries.
    let slots: [i64; 3] = [10, 20, 30];
    let published: usize = 3;

    if index < 0 || index as usize >= published {
        println!("missing");
    } else {
        println!("{}", slots[index as usize]);
    }
}
