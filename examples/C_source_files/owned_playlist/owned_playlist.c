/* Reads a count and up to 16 single-word track titles of at most 31 bytes.
 * Owns a heap copy of each title, prints them in reverse order, and releases
 * every loaded title even if reading or allocating a later title fails. */

#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void)
{
    int count;
    if (scanf("%3d", &count) != 1 || count < 0 || count > 16) {
        puts("invalid");
        return 0;
    }

    char *titles[16];
    size_t loaded = 0;
    int status = 0;
    while (loaded < (size_t)count) {
        char title[32];
        char separator;
        int fields = scanf("%31s%c", title, &separator);
        if (fields < 1 || ferror(stdin) ||
            (fields == 2 && !isspace((unsigned char)separator))) {
            puts("invalid");
            break;
        }

        size_t length = strlen(title) + 1;
        char *copy = malloc(length);
        if (copy == NULL) {
            fputs("allocation failed\n", stderr);
            status = 1;
            break;
        }
        memcpy(copy, title, length);
        titles[loaded++] = copy;
    }

    if (loaded == (size_t)count) {
        for (size_t i = loaded; i > 0; i--)
            puts(titles[i - 1]);
    }
    for (size_t i = 0; i < loaded; i++)
        free(titles[i]);
    return status;
}
