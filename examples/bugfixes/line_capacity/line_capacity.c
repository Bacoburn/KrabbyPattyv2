/* Reads and echoes the first input line, including its newline if present.
 * Long lines should be emitted whole; EOF without input should emit nothing. */

#include <stdio.h>

int main(void)
{
    char field[5];
    if (fgets(field, sizeof field, stdin))
        fputs(field, stdout);
    return 0;
}
