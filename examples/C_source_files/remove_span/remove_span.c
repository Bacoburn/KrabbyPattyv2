/* Reads a text line of at most 63 bytes followed by a byte offset and count.
 * Removes that span in place, including moving the terminating NUL. */

#include <stdio.h>
#include <string.h>

int main(void)
{
    char text[65];
    if (fgets(text, sizeof text, stdin) == NULL) {
        puts("invalid");
        return 0;
    }

    char *newline = strchr(text, '\n');
    int start, count;
    if (newline == NULL || scanf("%4d %4d", &start, &count) != 2 ||
        start < 0 || count < 0) {
        puts("invalid");
        return 0;
    }
    *newline = '\0';
    size_t length = (size_t)(newline - text);
    size_t offset = (size_t)start;
    size_t removed = (size_t)count;
    if (offset > length || removed > length - offset) {
        puts("invalid");
        return 0;
    }

    memmove(text + offset, text + offset + removed, length - offset - removed + 1);
    puts(text);
    return 0;
}
