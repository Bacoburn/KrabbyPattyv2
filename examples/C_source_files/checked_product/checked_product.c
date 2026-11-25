/* Reads two integers and prints their product when it fits in int.
 * A 64-bit intermediate keeps the overflow check free of undefined behavior. */

#include <stdint.h>
#include <stdio.h>

int main(void)
{
    int a, b;
    if (scanf("%d %d", &a, &b) != 2) {
        puts("invalid");
        return 0;
    }

    int64_t product = (int64_t)a * (int64_t)b;
    if (product < INT32_MIN || product > INT32_MAX) {
        puts("overflow");
        return 0;
    }

    printf("%lld\n", (long long)product);
    return 0;
}
