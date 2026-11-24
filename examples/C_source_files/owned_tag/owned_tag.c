/* Reads tag=VALUE and prints a nonempty printable ASCII value of at most 16 bytes.
 * Return an owned copy so the caller can use it after the input buffer goes away. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char *read_tag(void)
{
    char line[4 + 16];
    size_t used = 0;
    int byte;
    while ((byte = getchar()) != EOF && byte != '\n') {
        if (used == sizeof line || byte < 32 || byte > 126)
            return NULL;
        line[used++] = (char)byte;
    }
    if (ferror(stdin) || used <= 4 || memcmp(line, "tag=", 4) != 0)
        return NULL;

    size_t length = used - 4;
    char *tag = malloc(length + 1);
    if (tag != NULL) {
        memcpy(tag, line + 4, length);
        tag[length] = '\0';
    }
    return tag;
}

int main(void)
{
    char *tag = read_tag();
    if (tag == NULL) {
        puts("invalid");
        return 0;
    }
    puts(tag);
    free(tag);
    return 0;
}
