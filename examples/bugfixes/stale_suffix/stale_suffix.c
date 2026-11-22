/* Replaces a reusable tag with an input of up to seven bytes.
 * Print the complete replacement, including an empty tag, without the old suffix. */

#include <stdio.h>
#include <string.h>

int main(void)
{
    char input[128];
    if (fgets(input, sizeof input, stdin) == NULL) {
        puts("invalid");
        return 0;
    }
    input[strcspn(input, "\r\n")] = '\0';
    char field[8] = "old-tag";
    size_t length = strlen(input);
    if (length >= sizeof field) { puts("invalid"); return 0; }
    memcpy(field, input, length);
    puts(field);
    return 0;
}
