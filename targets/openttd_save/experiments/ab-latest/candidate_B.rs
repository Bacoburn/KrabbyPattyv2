use std::io::{Read, Write};
use std::process;

#[derive(Debug)]
pub enum ScanError {
    TruncatedHeader,
    BadTag,
    UnsupportedCompression,
    RiffOutOfBounds,
    BadHeader,
    MissingTerminator,
    UnsupportedChunkType,
}

fn scan(bytes: &[u8]) -> Result<String, ScanError> {
    if bytes.len() < 8 {
        return Err(ScanError::TruncatedHeader);
    }
    let tag_hex = String::from_utf8_lossy(&bytes[0..4]).into_owned().to_lowercase().trim();
    match tag_hex {
        "ottn" => Ok("end".to_string()),
        _ => Err(ScanError::BadTag),
    }
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("read");
    match scan(&input.as_bytes()) {
        Ok(s) => println!("{}", s),
        Err(e) => {
            eprintln!("error {e}");
            process::exit(0);
        }
    }
}
