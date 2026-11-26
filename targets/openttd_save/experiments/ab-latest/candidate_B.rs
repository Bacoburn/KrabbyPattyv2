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
    let mut pos = 8;

    loop {
        if pos + 4 > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }

        let chunk_tag = &bytes[pos..pos + 4];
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

            let len_low = bytes[pos + 5] as u32;
            let len_mid = bytes[pos + 6] as u32;
            let len_high = bytes[pos + 7] as u32;
            let len_ext = (type_byte >> 4) as u32;

            let length = len_low | (len_mid << 8) | (len_high << 16) | (len_ext << 24);

            output.push_str(&format!(
                "chunk {:02x}{:02x}{:02x}{:02x} riff {}\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3], length
            ));

            pos += 8 + length as usize;
        } else if chunk_type == 3 {
            // Table chunk
            pos += 5;

            output.push_str(&format!(
                "chunk {:02x}{:02x}{:02x}{:02x} table\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3]
            ));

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

                let (key_len, new_pos) = read_gamma(bytes, pos)?;
                pos = new_pos;

                if pos + key_len as usize > bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }

                let key_bytes = &bytes[pos..pos + key_len as usize];
                pos += key_len as usize;

                let key_hex: String = key_bytes.iter().map(|b| format!("{:02x}", b)).collect();
                output.push_str(&format!("field {} {:02x}\n", key_hex, field_type));
            }

            // Read records
            let mut record_count = 0u32;
            loop {
                let (rec_len, new_pos) = read_gamma(bytes, pos)?;
                pos = new_pos;

                if rec_len == 0 {
                    break;
                }

                record_count += 1;

                if rec_len > 1 {
                    let skip = (rec_len - 1) as usize;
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

    let mut length = 0u32;
    let mut extra_bytes = 0u32;

    if first_byte & 0x40 != 0 {
        if first_byte & 0x20 != 0 {
            if first_byte & 0x10 != 0 {
                length = 4;
            } else {
                length = 3;
            }
        } else {
            length = 2;
        }
    } else {
        length = 1;
    }

    let mask = 0x7F >> length;
    let mut value = (first_byte & mask) as u32;

    if length == 4 {
        // Read 4 bytes big-endian
        if pos + 4 > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        value = ((bytes[pos] as u32) << 24)
            | ((bytes[pos + 1] as u32) << 16)
            | ((bytes[pos + 2] as u32) << 8)
            | (bytes[pos + 3] as u32);
        pos += 4;
    } else {
        // Read extra bytes
        extra_bytes = length - 1;
        if pos + extra_bytes as usize > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        for i in 0..extra_bytes {
            value = (value << 8) | (bytes[pos + i as usize] as u32);
        }
        pos += extra_bytes as usize;
    }

    Ok((value, pos))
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
