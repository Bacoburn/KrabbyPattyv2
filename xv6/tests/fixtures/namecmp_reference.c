#include <stdint.h>
#include <stdio.h>

int namecmp(const char *, const char *);

int main(void)
{
    char pair[28];
    size_t size;

    while ((size = fread(pair, 1, sizeof pair, stdin)) != 0) {
        if (size != sizeof pair)
            return 1;
        uint32_t result = (uint32_t)namecmp(pair, pair + 14);
        for (int byte = 0; byte < 4; byte++)
            if (putchar((result >> (8 * byte)) & 0xff) == EOF)
                return 1;
    }
    return ferror(stdin) || fflush(stdout) == EOF;
}
