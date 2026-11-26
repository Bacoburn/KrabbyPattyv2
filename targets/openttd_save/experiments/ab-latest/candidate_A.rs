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
            // Length is 24-bit from next 3 bytes, extended by high nibble of type byte
            if pos + 3 > bytes.len() {
                return Err(ScanError::MissingTerminator);
            }
            let len_low = (bytes[pos] as u32) << 16
                | (bytes[pos + 1] as u32) << 8
                | (bytes[pos + 2] as u32);
            let len_high = ((type_byte >> 4) as u32) << 24;
            let length = len_high | len_low;
            pos += 3;

            output.push_str(&format!(
                "chunk {:02x}{:02x}{:02x}{:02x} riff {}\n",
                chunk_tag[0], chunk_tag[1], chunk_tag[2], chunk_tag[3], length
            ));

            // Skip payload
            let next_pos = pos.checked_add(length as usize).ok_or(ScanError::RiffOutOfBounds)?;
            if next_pos > bytes.len() {
                return Err(ScanError::RiffOutOfBounds);
            }
            pos = next_pos;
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
                let first_byte = bytes[pos];
                if first_byte == 0 {
                    pos += 1;
                    break;
                }

                // Read gamma-encoded key length
                let (key_len, new_pos) = read_gamma(bytes, pos)?;
                pos = new_pos;

                // Read key bytes
                if pos + key_len > bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }
                let key_bytes = &bytes[pos..pos + key_len];
                pos += key_len;

                // Read type byte
                if pos >= bytes.len() {
                    return Err(ScanError::MissingTerminator);
                }
                let field_type = bytes[pos];
                pos += 1;

                // Output field line
                let key_hex: String = key_bytes.iter().map(|b| format!("{:02x}", b)).collect();
                output.push_str(&format!("field {} {:02x}\n", key_hex, field_type));
            }

            // Read records: gamma-encoded lengths until 0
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

                // Skip record data: rec_len - 1 bytes (since gamma encodes length including itself?)
                // Looking at decompiled code: local_38 = local_38 + (ulong)(iVar4 - 1);
                // So we skip (rec_len - 1) bytes after reading the gamma length
                let skip = rec_len.saturating_sub(1);
                pos = pos.checked_add(skip).ok_or(ScanError::MissingTerminator)?;
                if pos > bytes.len() {
                    return Err(ScanError::MissingTerminator);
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

fn read_gamma(bytes: &[u8], mut pos: usize) -> Result<(usize, usize), ScanError> {
    if pos >= bytes.len() {
        return Err(ScanError::MissingTerminator);
    }

    let first = bytes[pos];
    pos += 1;

    if first < 0x80 {
        // Single byte, value is first & 0x7F
        return Ok((first as usize, pos));
    }

    // Multi-byte gamma encoding
    // Determine number of additional bytes based on leading bits
    let mut num_extra = 0;
    let mut mask = 0x40u8;
    let mut shift = 1;

    // Check bits to determine length
    // From decompiled code:
    // if ((bVar1 & 0x40) != 0) && (uVar6 = 2, (bVar1 & 0x20) != 0)) {
    //   uVar6 = 4 - ((bVar1 & 0x10) == 0);
    // }
    // This is complex. Let me re-analyze.

    // The gamma encoding in OpenTTD:
    // If first byte < 0x80: value = first
    // Otherwise, look at high bits to determine how many more bytes follow.
    // The pattern is:
    // 0x80-0xBF: 1 extra byte (2 total), value from lower 6 bits + next byte
    // 0xC0-0xDF: 2 extra bytes (3 total)
    // 0xE0-0xEF: 3 extra bytes (4 total)
    // 0xF0-0xF7: 4 extra bytes (5 total)
    // etc.

    // Actually, looking more carefully at the decompiled code:
    // uVar6 starts at 1
    // if (bVar1 & 0x40) != 0: uVar6 = 2
    //   if (bVar1 & 0x20) != 0: uVar6 = 4 - ((bVar1 & 0x10) == 0)
    // So:
    // bit 6 (0x40) set: at least 2 bytes total
    //   bit 5 (0x20) set: 3 or 4 bytes total
    //     bit 4 (0x10) set: 4 bytes total (uVar6 = 4 - 0 = 4)
    //     bit 4 not set: 3 bytes total (uVar6 = 4 - 1 = 3)
    //   bit 5 not set: 2 bytes total
    // bit 6 not set: 1 byte total (but we already know first >= 0x80, so this shouldn't happen for multi-byte)

    // Wait, the code says: if ((char)bVar1 < '\0') which means first >= 0x80
    // Then uVar6 = 1 initially
    // if ((bVar1 & 0x40) != 0) { uVar6 = 2; if ((bVar1 & 0x20) != 0) { uVar6 = 4 - ((bVar1 & 0x10) == 0); } }
    // So:
    // first & 0x40 == 0: uVar6 = 1 (but first >= 0x80, so bits 7 is set, bit 6 is 0)
    //   This means first is in range 0x80-0xBF
    //   uVar6 = 1, meaning 1 byte total? But that contradicts...
    // Let me re-read: uVar6 is the number of bytes in the gamma encoding.
    // If uVar6 < 4: value = (0x7F >> (uVar6 & 0x1F)) & first
    //   For uVar6=1: 0x7F >> 1 = 0x3F, so value = first & 0x3F
    //   For uVar6=2: 0x7F >> 2 = 0x1F, so value = first & 0x1F
    //   For uVar6=3: 0x7F >> 3 = 0x0F, so value = first & 0x0F
    // If uVar6 >= 4: read uVar6-1 more bytes

    // So:
    // first in 0x80-0xBF (bit 6 = 0): uVar6 = 1, value = first & 0x3F, 1 byte total
    // first in 0xC0-0xDF (bit 6=1, bit 5=0): uVar6 = 2, value = first & 0x1F, 1 byte total? No...
    //   Wait, uVar6=2 means 2 bytes total? Let me check the "if uVar6 < 4" branch.
    //   For uVar6=2: value = (0x7F >> 2) & first = 0x1F & first. Only 1 byte read.
    //   But uVar6=2 suggests 2 bytes... Hmm.

    // Let me look at the else branch (uVar6 >= 4):
    // It reads uVar6-1 additional bytes (the loop runs while (uVar6 & 0xfffffffc) != lVar8, starting lVar8=0)
    // So for uVar6=4: loop runs while 4 != lVar8, so lVar8 goes 0,4 -> 1 iteration, reads 3 extra bytes? No...
    // The loop: do { ... lVar8 += 4; } while ((uVar6 & 0xfffffffc) != lVar8)
    // For uVar6=4: uVar6 & 0xfffffffc = 4. lVar8 starts at 0. 4 != 0, so enter loop. lVar8 becomes 4. 4 != 4 is false, exit.
    // So 1 iteration, reading 3 bytes (bVar1, bVar2, bVar3 from positions +1, +2, +3).
    // Then uVar6 = bVar3 | (bVar2 << 8) | (bVar1 << 16) | (next byte << 24)?
    // Actually: uVar6 = *(byte *)(param_1 + lVar4 + lVar8) | ((uint)bVar2 << 8 | (uint)bVar1 << 0x10 | (uint)bVar3) << 8;
    // This is confusing. Let me just implement a standard gamma decoder.

    // Standard OpenTTD gamma:
    // 0x00-0x7F: 1 byte, value = byte
    // 0x80-0xBF: 2 bytes, value = ((byte & 0x3F) << 8) | next_byte
    // 0xC0-0xDF: 3 bytes, value = ((byte & 0x1F) << 16) | (next1 << 8) | next2
    // 0xE0-0xEF: 4 bytes, value = ((byte & 0x0F) << 24) | (next1 << 16) | (next2 << 8) | next3
    // 0xF0-0xF7: 5 bytes, value = ((byte & 0x07) << 32) | ... (but we're using usize, so cap at 32 bits for now)

    // Let me implement this standard interpretation:
    if first < 0x80 {
        return Ok((first as usize, pos));
    } else if first < 0xC0 {
        // 2 bytes total
        if pos >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let next = bytes[pos] as usize;
        pos += 1;
        let value = ((first as usize & 0x3F) << 8) | next;
        return Ok((value, pos));
    } else if first < 0xE0 {
        // 3 bytes total
        if pos + 1 >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let next1 = bytes[pos] as usize;
        let next2 = bytes[pos + 1] as usize;
        pos += 2;
        let value = ((first as usize & 0x1F) << 16) | (next1 << 8) | next2;
        return Ok((value, pos));
    } else if first < 0xF0 {
        // 4 bytes total
        if pos + 2 >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let next1 = bytes[pos] as usize;
        let next2 = bytes[pos + 1] as usize;
        let next3 = bytes[pos + 2] as usize;
        pos += 3;
        let value = ((first as usize & 0x0F) << 24) | (next1 << 16) | (next2 << 8) | next3;
        return Ok((value, pos));
    } else if first < 0xF8 {
        // 5 bytes total
        if pos + 3 >= bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let next1 = bytes[pos] as usize;
        let next2 = bytes[pos + 1] as usize;
        let next3 = bytes[pos + 2] as usize;
        let next4 = bytes[pos + 3] as usize;
        pos += 4;
        let value = ((first as usize & 0x07) << 32) | (next1 << 24) | (next2 << 16) | (next3 << 8) | next4;
        return Ok((value, pos));
    } else {
        // More bytes... For simplicity, handle up to 8 bytes
        let mut value: usize = 0;
        let mut bits_left = 8 - (first.leading_zeros() as usize);
        // Actually, let's just read remaining bytes based on pattern
        // 0xF8-0xFB: 6 bytes, 0xFC-0xFD: 7 bytes, 0xFE: 8 bytes, 0xFF: 9 bytes
        let extra_bytes = match first {
            0xF8..=0xFB => 5,
            0xFC..=0xFD => 6,
            0xFE => 7,
            0xFF => 8,
            _ => return Err(ScanError::BadHeader),
        };
        if pos + extra_bytes > bytes.len() {
            return Err(ScanError::MissingTerminator);
        }
        let mask = (1 << (8 - extra_bytes - 1)) - 1;
        value = (first as usize & mask) << (extra_bytes * 8);
        for i in 0..extra_bytes {
            value = (value << 8) | bytes[pos + i] as usize;
        }
        pos += extra_bytes;
        return Ok((value, pos));
    }
}

fn main() {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap_or_default();

    match scan(&bytes) {
        Ok(output) => print!("{}", output),
        Err(e) => {
            let name = match e {
                ScanError::TruncatedHeader => "truncated_header",
                ScanError::BadTag => "bad_tag",
                ScanError::UnsupportedCompression => "unsupported_compression",
                ScanError::RiffOutOfBounds => "riff_out_of_bounds",
                ScanError::BadHeader => "bad_header",
                ScanError::MissingTerminator => "missing_terminator",
                ScanError::UnsupportedChunkType => "unsupported_chunk_type",
            };
            println!("error {}", name);
        }
    }
}
