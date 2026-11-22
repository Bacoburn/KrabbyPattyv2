use std::io;

fn main() {
    let mut line = String::new();
    let last = io::stdin().read_line(&mut line).ok().and_then(|_| line.trim().parse::<u8>().ok());
    let Some(last) = last else {
        println!("invalid");
        return;
    };
    let stored = [0x41, 0, 0x42, 0];
    let input = [0x41, 0, last, 0];
    println!("{}", if stored == input { "equal" } else { "different" });
}
