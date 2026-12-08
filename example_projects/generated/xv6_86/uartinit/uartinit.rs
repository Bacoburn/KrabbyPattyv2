pub fn uartinit(
    mut write: impl FnMut(u16, u8),
    mut status: impl FnOnce() -> u8,
) -> bool {
    // Program UART registers in the specified order
    write(2, 0);  // IER/DLM: write 0 (DLAB=1, IER=0)
    write(3, 0x80); // LCR: set DLAB=1
    write(0, 12);   // RBR/THR: divisor low byte (12 for 115200 baud)
    write(1, 0);    // IER/DLL: divisor high byte (0)
    write(3, 0x03); // LCR: reset DLAB, set 8N1 (0x03)
    write(4, 0);    // MCR: disable loopback (0)
    write(1, 0x01); // IER: enable RX interrupt (0x01)

    // Read status once
    let st = status();
    
    // Return false only for 0xff (UART not present)
    st != 0xff
}
