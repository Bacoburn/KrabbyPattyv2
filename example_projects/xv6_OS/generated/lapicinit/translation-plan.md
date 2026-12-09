1. Return immediately if there is no local APIC.
2. Use the callbacks to enable the APIC, configure the timer, and mask LINT0 and LINT1.
3. Read the version once and mask PCINT only when the version field in bits 16 through 23 is at least four.
4. Program the error vector, clear ESR twice, acknowledge outstanding interrupts, and send INIT level deassert. Poll delivery before setting the task priority to zero.
