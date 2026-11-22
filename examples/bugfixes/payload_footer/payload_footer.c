#include <stdio.h>

int main(void)
{
    long long payload, capacity;
    if (scanf("%11lld %11lld", &payload, &capacity) != 2 ||
        payload < -1000000000LL || payload > 1000000000LL ||
        capacity < -1000000000LL || capacity > 1000000000LL) {
        puts("invalid");
        return 0;
    }
    if (payload < 0 || capacity < 0) { puts("invalid"); return 0; }
    puts(payload <= capacity ? "fits" : "too large");
    return 0;
}
