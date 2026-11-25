/* Reads two integers and prints their truncated quotient and remainder.
 * A zero divisor and INT_MIN / -1 are rejected before either operation runs,
 * so the reference never invokes undefined behavior. */

#include <stdint.h>
#include <stdio.h>

int main(void)
{
    int a, b;
    if (scanf("%d %d", &a, &b) != 2) {
        puts("invalid");
        return 0;
    }

    if (b == 0 || (a == INT32_MIN && b == -1)) {
        puts("undefined");
        return 0;
    }

    printf("%d %d\n", a / b, a % b);
    return 0;
}
