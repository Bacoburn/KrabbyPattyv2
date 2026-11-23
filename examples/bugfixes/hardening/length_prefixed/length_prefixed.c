/* Reads a one-byte length followed by up to eight payload bytes.
 * Prints payload length and byte sum. Rejects incomplete or oversized frames. */

#include <stdio.h>

int main(void)
{
    unsigned char payload[8];
    int length = getchar();
    if (length == EOF || length > (int)sizeof payload ||
        fread(payload, 1, (size_t)length, stdin) != (size_t)length) {
        puts("invalid");
        return 0;
    }
    unsigned int total = 0;
    for (int i = 0; i < length; i++)
        total += payload[i];
    printf("%d %u\n", length, total);
    return 0;
}
