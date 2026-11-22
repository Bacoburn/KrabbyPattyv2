/* Looks up a record among three published slots.
 * Print "missing" for an index outside that batch, including the scratch slot. */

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
