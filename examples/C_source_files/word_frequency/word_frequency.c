/* Counts ASCII words on stdin, ignoring letter case, and prints counts in
 * first-seen order. Accepts up to 32 distinct words of at most 31 letters. */

#include <stdint.h>
#include <stdio.h>
#include <string.h>

enum { MAX_WORDS = 32, WORD_CAPACITY = 32 };

struct entry {
    char word[WORD_CAPACITY];
    size_t count;
};

static int add_word(struct entry *entries, size_t *used, const char *word, size_t length)
{
    for (size_t i = 0; i < *used; i++) {
        if (strcmp(entries[i].word, word) == 0) {
            if (entries[i].count == SIZE_MAX)
                return 0;
            entries[i].count++;
            return 1;
        }
    }
    if (*used == MAX_WORDS)
        return 0;

    memcpy(entries[*used].word, word, length + 1);
    entries[*used].count = 1;
    (*used)++;
    return 1;
}

int main(void)
{
    struct entry entries[MAX_WORDS];
    size_t used = 0;
    char word[WORD_CAPACITY];
    size_t length = 0;
    for (;;) {
        int byte = getchar();
        if ('A' <= byte && byte <= 'Z')
            byte += 'a' - 'A';
        if ('a' <= byte && byte <= 'z') {
            if (length == sizeof word - 1) {
                puts("invalid");
                return 0;
            }
            word[length++] = (char)byte;
            continue;
        }
        if (ferror(stdin)) {
            fputs("read failed\n", stderr);
            return 1;
        }
        if (length != 0) {
            word[length] = '\0';
            if (!add_word(entries, &used, word, length)) {
                puts("invalid");
                return 0;
            }
            length = 0;
        }
        if (byte == EOF)
            break;
    }

    for (size_t i = 0; i < used; i++)
        printf("%s %zu\n", entries[i].word, entries[i].count);
    return 0;
}
