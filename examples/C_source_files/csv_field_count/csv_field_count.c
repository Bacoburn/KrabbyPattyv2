/* Counts fields in the first CSV-style line, including empty fields,
 * quoted commas, and doubled quotes. Rejects malformed quoting. */

#include <stdio.h>

enum field_state { FIELD_START, UNQUOTED, QUOTED, AFTER_QUOTE };

int main(void)
{
    enum field_state state = FIELD_START;
    size_t fields = 1;
    size_t bytes = 0;
    int byte;
    while ((byte = getchar()) != EOF && byte != '\n') {
        if (++bytes > 1024) {
            puts("invalid");
            return 0;
        }

        if (state == QUOTED) {
            if (byte == '"')
                state = AFTER_QUOTE;
        } else if (byte == ',') {
            fields++;
            state = FIELD_START;
        } else if (byte == '"' && (state == FIELD_START || state == AFTER_QUOTE)) {
            state = QUOTED;
        } else if (byte == '"' || state == AFTER_QUOTE) {
            puts("invalid");
            return 0;
        } else {
            state = UNQUOTED;
        }
    }

    if (ferror(stdin)) {
        fputs("read failed\n", stderr);
        return 1;
    }
    if (state == QUOTED || (byte == EOF && bytes == 0)) {
        puts("invalid");
        return 0;
    }
    printf("%zu\n", fields);
    return 0;
}
