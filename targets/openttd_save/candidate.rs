/* Human-written control candidate: proves the bipartite harness works.
 * This is NOT a model reconstruction result.  Model runs must use a fresh
 * output path and record prompts, model IDs and costs separately. */
#![forbid(unsafe_code)]

use std::io::{self, Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanError {
    TruncatedHeader,
    BadTag,
    UnsupportedCompression,
    RiffOutOfBounds,
    BadHeader,
    MissingTerminator,
    UnsupportedChunkType,
}

impl ScanError {
    fn code(self) -> &'static str {
        match self {
            ScanError::TruncatedHeader => "truncated_header",
            ScanError::BadTag => "bad_tag",
            ScanError::UnsupportedCompression => "unsupported_compression",
            ScanError::RiffOutOfBounds => "riff_out_of_bounds",
            ScanError::BadHeader => "bad_header",
            ScanError::MissingTerminator => "missing_terminator",
            ScanError::UnsupportedChunkType => "unsupported_chunk_type",
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

fn read_gamma(bytes: &[u8], position: &mut usize) -> Result<u32, ScanError> {
    let first = *bytes.get(*position).ok_or(ScanError::BadHeader)?;
    *position += 1;
    let mut leading = 0u32;
    while leading < 4 && (first & (0x80u8 >> leading)) != 0 {
        leading += 1;
    }
    if leading == 4 {
        return Err(ScanError::BadHeader);
    }
    let mut value = (first & (0x7Fu8 >> leading)) as u32;
    for _ in 0..leading {
        value = (value << 8) | *bytes.get(*position).ok_or(ScanError::BadHeader)? as u32;
        *position += 1;
    }
    Ok(value)
}

pub fn scan(bytes: &[u8]) -> Result<String, ScanError> {
    if bytes.len() < 8 {
        return Err(ScanError::TruncatedHeader);
    }
    match &bytes[..4] {
        b"OTTN" => {}
        b"OTTD" | b"OTTZ" | b"OTTX" => return Err(ScanError::UnsupportedCompression),
        _ => return Err(ScanError::BadTag),
    }

    let mut position = 8usize;
    let mut out = String::new();
    loop {
        let tag = bytes
            .get(position..position + 4)
            .ok_or(ScanError::MissingTerminator)?;
        position += 4;
        if tag == [0, 0, 0, 0] {
            out.push_str("end\n");
            return Ok(out);
        }
        let kind_type = *bytes.get(position).ok_or(ScanError::MissingTerminator)?;
        position += 1;
        let kind = kind_type & 0x0F;
        let tag_hex = hex(tag);

        if kind == 0 {
            let first = *bytes.get(position).ok_or(ScanError::MissingTerminator)?;
            let second = *bytes.get(position + 1).ok_or(ScanError::MissingTerminator)?;
            let third = *bytes.get(position + 2).ok_or(ScanError::MissingTerminator)?;
            position += 3;
            let length = ((first as usize) << 16)
                | (((kind_type >> 4) as usize) << 24)
                | ((second as usize) << 8)
                | third as usize;
            if position + length > bytes.len() {
                return Err(ScanError::RiffOutOfBounds);
            }
            out.push_str(&format!("chunk {} riff {}\n", tag_hex, length));
            position += length;
        } else if kind == 3 {
            let _header_size = read_gamma(bytes, &mut position)?;
            out.push_str(&format!("chunk {} table\n", tag_hex));
            loop {
                let field_type = *bytes.get(position).ok_or(ScanError::BadHeader)?;
                position += 1;
                if field_type == 0 {
                    break;
                }
                let key_length = read_gamma(bytes, &mut position)? as usize;
                let key = bytes
                    .get(position..position + key_length)
                    .ok_or(ScanError::BadHeader)?;
                position += key_length;
                out.push_str(&format!("field {} {:02x}\n", hex(key), field_type));
            }
            let mut records = 0usize;
            loop {
                let record_size = read_gamma(bytes, &mut position)? as usize;
                if record_size == 0 {
                    break;
                }
                position = position
                    .checked_add(record_size - 1)
                    .ok_or(ScanError::BadHeader)?;
                if position > bytes.len() {
                    return Err(ScanError::BadHeader);
                }
                records += 1;
            }
            out.push_str(&format!("records {}\n", records));
        } else {
            return Err(ScanError::UnsupportedChunkType);
        }
    }
}

fn main() {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).expect("stdin read failed");
    match scan(&bytes) {
        Ok(output) => print!("{}", output),
        Err(error) => println!("error {}", error.code()),
    }
}
