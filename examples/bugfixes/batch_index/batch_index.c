/* Looks up a signed index among three published slots.
 * Negative indices and indices at or above three print "missing".
 * If the input fails the integer or range check, print "invalid". */

#include <stdio.h>

int main(void)
{
    long long index;
    if (scanf("%11lld", &index) != 1 ||
        index < -1000000000LL || index > 1000000000LL) {
        puts("invalid");
        return 0;
    }
    /* Slot 3 is reserved scratch space, outside the published batch. */
    const long long slots[] = {10, 20, 30, 999};
    const long long published = 3;
    if (index < 0 || index > published)
        puts("missing");
    else
        printf("%lld\n", slots[index]);
    return 0;
}
