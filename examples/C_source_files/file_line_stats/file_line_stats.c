/* Opens the path given on the command line and prints byte and line counts.
 * A final unterminated line counts as one line. Checks file I/O and closes it. */

#include <limits.h>
#include <stdio.h>

int main(int argc, char **argv)
{
    if (argc != 2) {
        puts("invalid");
        return 0;
    }
    FILE *file = fopen(argv[1], "rb");
    if (file == NULL) {
        fputs("open failed\n", stderr);
        return 1;
    }

    unsigned long long bytes = 0;
    unsigned long long lines = 0;
    int last = EOF;
    int byte;
    const char *error = NULL;
    while ((byte = fgetc(file)) != EOF) {
        if (bytes == ULLONG_MAX) {
            error = "count overflow\n";
            break;
        }
        bytes++;
        if (byte == '\n')
            lines++;
        last = byte;
    }
    if (ferror(file))
        error = "read failed\n";
    if (fclose(file) != 0 && error == NULL)
        error = "close failed\n";
    if (error != NULL) {
        fputs(error, stderr);
        return 1;
    }

    if (bytes != 0 && last != '\n')
        lines++;
    printf("%llu %llu\n", bytes, lines);
    return 0;
}
