pub fn mpinit(
    entries: &[u8],
    capacity: usize,
    imcr_present: bool,
    mut record_cpu: impl FnMut(u8),
    mut record_ioapic: impl FnMut(u8),
    mask_external: impl FnOnce(),
) -> bool {
    let mut pos: usize = 0;
    let mut cpus_seen: usize = 0;

    while pos < entries.len() {
        let rtype = entries[pos];

        match rtype {
            0 => {
                if entries.len() - pos < 20 {
                    return false;
                }
                if cpus_seen < capacity {
                    record_cpu(entries[pos + 1]);
                    cpus_seen += 1;
                }
                pos += 20;
            }
            1 | 3 | 4 => {
                if entries.len() - pos < 8 {
                    return false;
                }
                pos += 8;
            }
            2 => {
                if entries.len() - pos < 8 {
                    return false;
                }
                record_ioapic(entries[pos + 1]);
                pos += 8;
            }
            _ => return false,
        }
    }

    if imcr_present {
        mask_external();
    }

    true
}
