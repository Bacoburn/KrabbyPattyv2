/* Applies up to 128 add/remove operations to a set of IDs from 0 to 63.
 * Input is a count followed by "add ID" or "remove ID" pairs. Prints the
 * remaining IDs in ascending order. */

#include <stdint.h>
#include <stdio.h>
#include <string.h>

int main(void)
{
    int operations;
    if (scanf("%4d", &operations) != 1 || operations < 0 || operations > 128) {
        puts("invalid");
        return 0;
    }

    uint64_t flags = 0;
    for (int i = 0; i < operations; i++) {
        char command[8];
        int id;
        if (scanf("%7s %3d", command, &id) != 2 || id < 0 || id >= 64) {
            puts("invalid");
            return 0;
        }

        uint64_t bit = UINT64_C(1) << id;
        if (strcmp(command, "add") == 0) {
            flags |= bit;
        } else if (strcmp(command, "remove") == 0) {
            flags &= ~bit;
        } else {
            puts("invalid");
            return 0;
        }
    }

    const char *separator = "";
    for (int id = 0; id < 64; id++) {
        if (flags & (UINT64_C(1) << id)) {
            printf("%s%d", separator, id);
            separator = " ";
        }
    }
    putchar('\n');
    return 0;
}
