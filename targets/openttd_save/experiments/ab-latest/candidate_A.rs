use std::fmt;
use std::io::{self, Read};

#[derive(Debug, Clone, Copy, PartialEq)]
enum ScanError {
    TruncatedHeader,
    BadTag,
    UnsupportedCompression,
    RiffOutOfBounds,
    BadHeader,
    MissingTerminator,
    UnsupportedChunkType,
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanError::TruncatedHeader => write!(f, "error: TruncatedHeader"),
            ScanError::BadTag => write!(f, "error: BadTag"),
            ScanError::UnsupportedCompression => write!(f, "error: UnsupportedCompression"),
            ScanError::RiffOutOfBounds => write!(f, "error: RiffOutOfBounds"),
            ScanError::BadHeader => write!(f, "error: BadHeader"),
            ScanError::MissingTerminator => write!(f, "error: MissingTerminator"),
            ScanError::UnsupportedChunkType => write!(f, "error: UnsupportedChunkType"),
        }
    }
}

pub fn scan(bytes: &[u8]) -> Result<String, ScanError> {
    if bytes.len() < 4 {
        return Err(ScanError::TruncatedHeader);
    }
    let tag = &bytes[0..4];
    match tag {
        b"OTTN" => Ok("end".to_string()),
        b"OTTD" | b"OTTZ" | b"OTTX" => Err(ScanError::UnsupportedCompression),
        _ => Err(ScanError::BadHeader),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    match scan(&input.as_bytes()) {
        Ok(s) => println!("{}", s),
        Err(e) => {
            println!("error {}", e);
            std::process::exit(0);
        }
    }
}
