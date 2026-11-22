/* Compares a stored four-byte tag against one containing a supplied data byte.
 * Equality must include the bytes after an embedded NUL. */

#include <stdio.h>
#include <string.h>

int main(void)
{
    int last;
    if (scanf("%3d", &last) != 1 || last < 0 || last > 255) {
        puts("invalid");
        return 0;
    }
    const unsigned char stored[] = {0x41, 0, 0x42, 0};
    const unsigned char input[] = {0x41, 0, (unsigned char)last, 0};
    puts(strcmp((const char *)stored, (const char *)input) == 0 ? "equal" : "different");
    return 0;
}
