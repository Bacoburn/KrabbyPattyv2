use std::io;

fn main() {
    let mut input = String::new();
    if !matches!(io::stdin().read_line(&mut input), Ok(bytes) if bytes > 0) {
        println!("invalid");
        return;
    }
    let input = input.trim_end_matches(['\r', '\n']);
    let preview: String = input.chars().take(2).collect();
    for byte in preview.bytes() {
        print!("{byte:02x}");
    }
    println!();
}
