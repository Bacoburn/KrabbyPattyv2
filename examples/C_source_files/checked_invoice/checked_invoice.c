/* Takes a quantity and a unit price in cents as command-line arguments.
 * Prints the total with two decimal places or reports multiplication overflow. */

#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>

static int parse_amount(const char *text, unsigned long long *value)
{
    if (*text < '0' || *text > '9')
        return 0;

    char *end;
    errno = 0;
    unsigned long long amount = strtoull(text, &end, 10);
    if (errno == ERANGE || *end != '\0')
        return 0;
    *value = amount;
    return 1;
}

int main(int argc, char **argv)
{
    unsigned long long quantity, unit_cents;
    if (argc != 3 || !parse_amount(argv[1], &quantity) ||
        !parse_amount(argv[2], &unit_cents)) {
        puts("invalid");
        return 0;
    }
    if (unit_cents != 0 && quantity > ULLONG_MAX / unit_cents) {
        puts("overflow");
        return 0;
    }

    unsigned long long cents = quantity * unit_cents;
    printf("%llu.%02llu\n", cents / 100, cents % 100);
    return 0;
}
