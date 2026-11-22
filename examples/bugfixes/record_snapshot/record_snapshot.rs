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
    let (Some(first), Some(second)) = (next(), next()) else {
        println!("invalid");
        return;
    };
    let mut buffer = first.to_string();
    let saved = buffer.clone();
    buffer.clear();
    buffer.push_str(&second.to_string());
    println!("{saved} {buffer}");
}
