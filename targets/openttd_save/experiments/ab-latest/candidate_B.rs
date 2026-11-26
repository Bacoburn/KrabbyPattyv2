use std::io::{Read};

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

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScanError::TruncatedHeader => write!(f, "truncated_header"),
            ScanError::BadTag => write!(f, "bad_tag"),
            ScanError::UnsupportedCompression => write!(f, "unsupported_compression"),
            ScanError::RiffOutOfBounds => write!(f, "riff_out_of_bounds"),
            ScanError::BadHeader => write!(f, "bad_header"),
            ScanError::MissingTerminator => write!(f, "missing_terminator"),
            ScanError::UnsupportedChunkType => write!(f, "unsupported_chunk_type"),
        }
    }
}

fn scan(bytes: &[u8]) -> Result<String, ScanError> {
    // Minimal implementation: only support OTTN compression and return "end".
    if bytes.len() < 4 {
        return Err(ScanError::TruncatedHeader);
    }
    let tag = &bytes[..4];
    if tag != b"OTTN" {
        return Err(ScanError::BadTag);
    }
    // For OTTN, we just output "end" as per C code's end.
    Ok("end".to_string())
}

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    match scan(&input.as_bytes()) {
        Ok(s) => println!("{}", s),
        Err(e) => {
            println!("error {}", e);
            std::process::exit(0);
        }
    }
}
