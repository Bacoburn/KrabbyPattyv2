1. Compare the complete input with the special backspace value 0x100.
2. For backspace, send 8, 32, and 8 to serial. Otherwise send the original i32 once.
3. After the serial writes, pass the unchanged input to the display.
