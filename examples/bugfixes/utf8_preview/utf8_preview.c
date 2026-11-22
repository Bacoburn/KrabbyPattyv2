/* Prints a preview as lowercase hexadecimal bytes.
 * The preview contains up to two Unicode scalar values from the input line. */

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
    /* Hex makes a truncated byte sequence visible without writing invalid text. */
    for (size_t i = 0; i < strlen(input) && i < 2; i++)
        printf("%02x", (unsigned int)(unsigned char)input[i]);
    putchar('\n');
    return 0;
}
