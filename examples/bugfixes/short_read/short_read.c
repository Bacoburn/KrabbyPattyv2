/* Sums a sensor read into a reused four-slot buffer.
 * Only the slots reported as received belong to the current sample. */

#include <stdio.h>

int main(void)
{
    long long received;
    if (scanf("%11lld", &received) != 1 ||
        received < -1000000000LL || received > 1000000000LL) {
        puts("invalid");
        return 0;
    }
    const int buffer[] = {10, 20, 90, 91};
    if (received < 0 || received > 4) { puts("invalid"); return 0; }
    int total = 0;
    for (size_t i = 0; i < 4; i++)
        total += buffer[i];
    printf("%d\n", total);
    return 0;
}
