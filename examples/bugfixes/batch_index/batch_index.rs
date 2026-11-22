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
    let (Some(index),) = (next(),) else {
        println!("invalid");
        return;
    };
    let published = [10, 20, 30];
    match usize::try_from(index).ok().and_then(|i| published.get(i)) {
        Some(value) => println!("{value}"),
        None => println!("missing"),
    }
}
