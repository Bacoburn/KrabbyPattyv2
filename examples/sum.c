#include <stdio.h>

int main(void) {
    int left, right;
    if (scanf("%d %d", &left, &right) != 2) {
        fputs("expected two integers\n", stderr);
        return 2;
    }
    printf("%lld\n", (long long)left + right);
    return 0;
}
