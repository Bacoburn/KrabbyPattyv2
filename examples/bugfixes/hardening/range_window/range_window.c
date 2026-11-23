/* Prints a start/count window from six stored samples.
 * Validate both bounds before indexing. An empty window prints a blank line. */

#include <stdio.h>

int main(void)
{
    const int samples[] = {10, 20, 30, 40, 50, 60};
    const long long length = sizeof samples / sizeof samples[0];
    long long start, count;

    if (scanf("%11lld %11lld", &start, &count) != 2 ||
        start < 0 || start > length || count < 0 || count > length - start) {
        puts("invalid");
        return 0;
    }
    for (long long i = 0; i < count; i++)
        printf("%s%d", i == 0 ? "" : " ", samples[start + i]);
    putchar('\n');
    return 0;
}
