use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let mut fields = input.split_whitespace();
    let mut next = || {
        let value = fields.next()?.parse::<i64>().ok()?;
        (-1_000_000_000..=1_000_000_000).contains(&value).then_some(value)
    };
    let (Some(payload), Some(capacity)) = (next(), next()) else {
        println!("invalid");
        return;
    };
    if payload < 0 || capacity < 0 {
        println!("invalid");
        return;
    }
    let fits = payload.checked_add(2).is_some_and(|total| total <= capacity);
    println!("{}", if fits { "fits" } else { "too large" });
}
