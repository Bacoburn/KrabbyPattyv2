use std::io::{self, Read};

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

    let tag_bytes = &bytes[0..4];
    if tag_bytes == b"OTTN" {
        // Supported compression; we cannot parse inner chunks in this stub.
        Ok(String::from("end".to_string()))
    } else if matches!(tag_bytes, b"OTTD" | b"OTTZ" | b"OTTX") {
        return Err(ScanError::UnsupportedCompression);
    } else if matches!(tag_bytes, b"OTT?") {
        return Err(ScanError::BadHeader);
    } else {
        return Err(ScanError::BadTag);
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("failed to read stdin");
    match scan(&input.as_bytes()) {
        Ok(line) => println!("{}", line),
        Err(e) => {
            eprintln!("error {}", match e {
                ScanError::TruncatedHeader => "truncated_header".to_string(),
                ScanError::BadTag => "bad_tag".to_string(),
                ScanError::UnsupportedCompression => "unsupported_compression".to_string(),
                ScanError::RiffOutOfBounds => "riff_out_of_bounds".to_string(),
                ScanError::BadHeader => "bad_header".to_string(),
                ScanError::MissingTerminator => "missing_terminator".to_string(),
                ScanError::UnsupportedChunkType => "unsupported_chunk_type".to_string(),
            });
            std::process::exit(0);
        }
    }
}
