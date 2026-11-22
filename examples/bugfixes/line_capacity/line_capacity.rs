use std::io;

fn main() -> io::Result<()> {
    let mut field = String::new();
    io::stdin().read_line(&mut field)?;
    print!("{field}");
    Ok(())
}
