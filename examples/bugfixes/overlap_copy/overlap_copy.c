/* Shifts the first three bytes of a five-byte buffer to a supplied offset.
 * Copy the original bytes even when the source and destination overlap. */

#include <stdio.h>

int main(void)
{
    long long shift;
    if (scanf("%11lld", &shift) != 1 ||
        shift < -1000000000LL || shift > 1000000000LL) {
        puts("invalid");
        return 0;
    }
    unsigned char bytes[] = {1, 2, 3, 4, 5};
    if (shift < 0 || shift > 2) { puts("invalid"); return 0; }
    for (size_t i = 0; i < 3; i++)
        bytes[shift + i] = bytes[i];
    printf("%d %d %d %d %d\n", bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]);
    return 0;
}
