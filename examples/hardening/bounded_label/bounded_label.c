/* Echoes a label of 1–8 ASCII letters, digits, or hyphens from the first line.
 * Rejects malformed or oversized labels. C reserves a separate NUL byte. */

#include <stdio.h>

static int label_byte(int byte)
{
    return (byte >= 'A' && byte <= 'Z') ||
           (byte >= 'a' && byte <= 'z') ||
           (byte >= '0' && byte <= '9') || byte == '-';
}

int main(void)
{
    char label[9];
    size_t used = 0;
    int byte;

    while ((byte = getchar()) != EOF && byte != '\n') {
        if (used == sizeof label - 1 || !label_byte(byte)) {
            puts("invalid");
            return 0;
        }
        label[used++] = (char)byte;
    }
    if (used == 0 || ferror(stdin)) {
        puts("invalid");
        return 0;
    }
    label[used] = '\0';
    puts(label);
    return 0;
}
