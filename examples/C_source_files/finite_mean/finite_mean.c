/* Takes one or more numeric command-line arguments and prints their mean
 * to three decimal places. Rejects nonfinite values and magnitudes above 1e100. */

#include <errno.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv)
{
    if (argc < 2) {
        puts("invalid");
        return 0;
    }

    double mean = 0.0;
    for (int i = 1; i < argc; i++) {
        char *end;
        errno = 0;
        double value = strtod(argv[i], &end);
        if (end == argv[i] || *end != '\0' || errno == ERANGE ||
            !isfinite(value) || fabs(value) > 1e100) {
            puts("invalid");
            return 0;
        }
        mean += (value - mean) / i;
    }
    printf("%.3f\n", mean);
    return 0;
}
