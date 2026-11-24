/* Reads binary data until EOF and prints each run as a decimal count and
 * a two-digit hex byte. Splits runs longer than 255 bytes. */

#include <stdio.h>

int main(void)
{
    unsigned count = 0;
    int previous = EOF;
    int byte;
    while ((byte = getchar()) != EOF) {
        if (count != 0 && (byte != previous || count == 255)) {
            if (printf("%u %02x\n", count, (unsigned)previous) < 0)
                return 1;
            count = 0;
        }
        previous = byte;
        count++;
    }
    if (ferror(stdin)) {
        fputs("read failed\n", stderr);
        return 1;
    }
    if (count != 0 && printf("%u %02x\n", count, (unsigned)previous) < 0)
        return 1;
    return fflush(stdout) == EOF;
}
