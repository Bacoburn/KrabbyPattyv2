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
    if tag != b"OTTN" {
        if tag == b"OTTD" || tag == b"OTTZ" || tag == b"OTTX" {
            return Err(ScanError::UnsupportedCompression);
        }
        return Err(ScanError::BadTag);
    }

    let mut output = String::new();
    let mut pos = 8; // Skip 4-byte tag, 2-byte version, 2 legacy bytes

    loop {
        if pos + 4 > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }

        let chunk_tag = &bytes[pos..pos + 4];
        
        // Check for terminator (4 zero bytes)
        if chunk_tag == [0, 0, 0, 0] {
            output.push_str("end\n");
            break;
        }

        if pos + 5 > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }

        let type_byte = bytes[pos + 4];
        let chunk_type = type_byte & 0x0F;

        if chunk_type == 0 {
            // Riff chunk
            if pos + 8 > bytes.len() {
                return Err(ScanError::MissingTerminator);
            }
            
            // Length is 24-bit big-endian from bytes pos+5, pos+6, pos+7
            // Extended by high nibble of type_byte
            let len_low = ((bytes[pos + 5] as u32) << 16) 
                        | ((bytes[pos + 6] as u32) << 8) 
                        | (bytes[pos + 7] as u32);
            let len_high = ((type_byte >> 4) as u32) << 24;
            let length = len_low | len_high;

            output.push_str(&format!("chunk {:02x}{:02x}{:02x}{:02x} riff {}\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3], length));

            pos += 8 + length as usize;
        } else if chunk_type == 3 {
            // Table chunk
            output.push_str(&format!("chunk {:02x}{:02x}{:02x}{:02x} table\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3]));
            
            pos += 5; // Move past tag and type byte

            // Read fields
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
                let (key_len, new_pos) = read_gamma(bytes, pos)?;
                pos = new_pos;

                if pos + key_len as usize > bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }

                // Print field key as hex
                output.push_str("field ");
                for i in 0..key_len as usize {
                    output.push_str(&format!("{:02x}", bytes[pos + i]));
                }
                output.push_str(&format!(" {:02x}\n", field_type));

                pos += key_len as usize;
            }

            // Read records
            let mut record_count = 0u32;
            loop {
                if pos >= bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }
                let (rec_len, new_pos) = read_gamma(bytes, pos)?;
                pos = new_pos;

                if rec_len == 0 {
                    break;
                }

                record_count += 1;
                // Skip record data: rec_len - 1 bytes (gamma length includes the length byte itself in some interpretations, 
                // but based on C code: local_38 = local_38 + (ulong)(iVar4 - 1);
                // So we skip rec_len - 1 bytes after reading the gamma length)
                if rec_len > 0 {
                    let skip = rec_len as usize - 1;
                    if pos + skip > bytes.len() {
                        return Err(ScanError::MissingTerminator);
                    }
                    pos += skip;
                }
            }

            output.push_str(&format!("records {}\n", record_count));
        } else {
            return Err(ScanError::UnsupportedChunkType);
        }
    }

    Ok(output)
}

fn read_gamma(bytes: &[u8], mut pos: usize) -> Result<(u32, usize), ScanError> {
    if pos >= bytes.len() {
        return Err(ScanError::MissingTerminator);
    }

    let first_byte = bytes[pos];
    pos += 1;

    if first_byte < 0x80 {
        return Ok((first_byte as u32, pos));
    }

    // Determine number of additional bytes based on high bits
    let mut num_extra = 0;
    let mut mask = 0x7F;
    
    if first_byte & 0x40 != 0 {
        num_extra = 1;
        mask = 0x3F;
        if first_byte & 0x20 != 0 {
            num_extra = 2;
            mask = 0x1F;
            if first_byte & 0x10 != 0 {
                num_extra = 3;
                mask = 0x0F;
            }
        }
    }

    let mut value = (first_byte & mask) as u32;

    for _ in 0..num_extra {
        if pos >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        value = (value << 8) | (bytes[pos] as u32);
        pos += 1;
    }

    Ok((value, pos))
}

fn main() {
    let mut buffer = Vec::new();
    if io::stdin().read_to_end(&mut buffer).is_err() {
        println!("error truncated_header");
        return;
    }

    match scan(&buffer) {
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
