/* Captures an earlier record and then reuses its formatting buffer.
 * Print the earlier value and the current value in that order. */

#include <stdio.h>

int main(void)
{
    long long first, second;
    if (scanf("%11lld %11lld", &first, &second) != 2 ||
        first < -1000000000LL || first > 1000000000LL ||
        second < -1000000000LL || second > 1000000000LL) {
        puts("invalid");
        return 0;
    }
    char buffer[32];
    snprintf(buffer, sizeof buffer, "%lld", first);
    const char *saved = buffer;
    snprintf(buffer, sizeof buffer, "%lld", second);
    printf("%s %s\n", saved, buffer);
    return 0;
}
