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

pub fn scan(bytes: &[u8]) -> Result<String, ScanError> {
    if bytes.len() < 8 {
        return Err(ScanError::TruncatedHeader);
    }

    let tag = &bytes[0..4];
    if tag == b"OTTN" {
        // Supported
    } else if tag == b"OTTD" || tag == b"OTTZ" || tag == b"OTTX" {
        return Err(ScanError::UnsupportedCompression);
    } else {
        return Err(ScanError::BadTag);
    }

    let mut output = String::new();
    let mut pos = 8; // Skip 4-byte tag, 2-byte version, 2 legacy bytes

    loop {
        // Check for terminator (4 zero bytes)
        if pos + 4 > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        if bytes[pos] == 0 && bytes[pos + 1] == 0 && bytes[pos + 2] == 0 && bytes[pos + 3] == 0 {
            output.push_str("end\n");
            break;
        }

        // Read chunk tag (4 bytes)
        let chunk_tag = &bytes[pos..pos + 4];
        pos += 4;

        // Read type byte
        if pos >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let type_byte = bytes[pos];
        pos += 1;

        let chunk_type = type_byte & 0x0F;

        if chunk_type == 0 {
            // Riff chunk
            // Length is 24-bit big-endian from next 3 bytes, extended by high nibble of type_byte
            if pos + 3 > bytes.len() {
                return Err(ScanError::MissingTerminator);
            }
            let len_low = ((bytes[pos] as u32) << 16)
                | ((bytes[pos + 1] as u32) << 8)
                | (bytes[pos + 2] as u32);
            let len_high = ((type_byte >> 4) as u32) << 24;
            let length = len_high | len_low;
            pos += 3;

            // Check if length is valid (not out of bounds)
            if pos + length as usize > bytes.len() {
                return Err(ScanError::RiffOutOfBounds);
            }

            output.push_str(&format!(
                "chunk {:02x}{:02x}{:02x}{:02x} riff {}\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3], length
            ));

            // Skip payload
            pos += length as usize;
        } else if chunk_type == 3 {
            // Table chunk
            output.push_str(&format!(
                "chunk {:02x}{:02x}{:02x}{:02x} table\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3]
            ));

            // Read fields: gamma-encoded key length, then key bytes, then type byte
            loop {
                if pos >= bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }
                let field_type = bytes[pos];
                if field_type == 0 {
                    pos += 1;
                    break;
                }
                pos += 1;

                // Read gamma-encoded key length
                let key_len = read_gamma(bytes, &mut pos)?;

                // Read key bytes
                if pos + key_len as usize > bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }
                let key_bytes = &bytes[pos..pos + key_len as usize];
                pos += key_len as usize;

                // Output field line
                let key_hex: String = key_bytes.iter().map(|b| format!("{:02x}", b)).collect();
                output.push_str(&format!("field {} {:02x}\n", key_hex, field_type));
            }

            // Read records: gamma-encoded lengths until 0
            let mut record_count = 0u32;
            loop {
                let rec_len = read_gamma(bytes, &mut pos)?;
                if rec_len == 0 {
                    break;
                }
                record_count += 1;
                // Skip record data (rec_len - 1 bytes after the gamma length itself)
                // Actually, looking at the C code: local_38 = local_38 + (iVar4 - 1)
                // So we skip (rec_len - 1) bytes
                if rec_len > 0 {
                    let skip = (rec_len - 1) as usize;
                    if pos + skip > bytes.len() {
                        return Err(ScanError::MissingTerminator);
                    }
                    pos += skip;
                }
            }
            output.push_str(&format!("records {}\n", record_count));
        } else {
            // Array, SparseArray, SparseTable, etc.
            return Err(ScanError::UnsupportedChunkType);
        }
    }

    Ok(output)
}

fn read_gamma(bytes: &[u8], pos: &mut usize) -> Result<u32, ScanError> {
    if *pos >= bytes.len() {
        return Err(ScanError::MissingTerminator);
    }
    let first = bytes[*pos];
    *pos += 1;

    if first < 0x80 {
        return Ok(first as u32);
    }

    // Determine number of additional bytes based on high bits
    let mut num_extra = 0u32;
    let mut value = 0u32;

    if first & 0x40 != 0 {
        num_extra = 2;
        if first & 0x20 != 0 {
            num_extra = 4;
            if first & 0x10 == 0 {
                num_extra = 3;
            }
        }
    } else {
        num_extra = 1;
    }

    // Extract initial value from first byte
    let mask = 0x7F >> (num_extra & 0x1F);
    value = (first & mask as u8) as u32;

    // Read additional bytes
    for _ in 0..num_extra {
        if *pos >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let b = bytes[*pos];
        *pos += 1;
        value = (value << 8) | (b as u32);
    }

    Ok(value)
}

fn main() {
    let mut bytes = Vec::new();
    if io::stdin().read_to_end(&mut bytes).is_err() {
        println!("error truncated_header");
        return;
    }

    match scan(&bytes) {
        Ok(output) => print!("{}", output),
        Err(e) => {
            let msg = match e {
                ScanError::TruncatedHeader => "error truncated_header",
                ScanError::BadTag => "error bad_tag",
                ScanError::UnsupportedCompression => "error unsupported_compression",
                ScanError::RiffOutOfBounds => "error riff_out_of_bounds",
                ScanError::BadHeader => "error bad_header",
                ScanError::MissingTerminator => "error missing_terminator",
                ScanError::UnsupportedChunkType => "error unsupported_chunk_type",
            };
            println!("{}", msg);
        }
    }
}
