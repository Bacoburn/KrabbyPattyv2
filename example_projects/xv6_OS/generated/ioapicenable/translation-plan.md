1. Compute the low register index as 0x10 + 2 * irq.
2. Write the IRQ vector 0x20 + irq to the low register.
3. Write the destination APIC ID shifted left 24 bits to the next register.
