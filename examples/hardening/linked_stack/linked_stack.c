/* Processes push INTEGER and pop commands from stdin.
 * Pop prints the last value or "empty". Each allocated node is freed exactly once. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct node {
    int value;
    struct node *next;
};

int main(void)
{
    struct node *top = NULL;
    char command[5];
    int status = 0;

    while (scanf("%4s", command) == 1) {
        if (strcmp(command, "push") == 0) {
            int value;
            if (scanf("%8d", &value) != 1) {
                puts("invalid");
                break;
            }
            struct node *item = malloc(sizeof *item);
            if (item == NULL) {
                fputs("allocation failed\n", stderr);
                status = 1;
                break;
            }
            item->value = value;
            item->next = top;
            top = item;
        } else if (strcmp(command, "pop") == 0) {
            if (top == NULL) {
                puts("empty");
                continue;
            }
            struct node *item = top;
            top = item->next;
            printf("%d\n", item->value);
            free(item);
        } else {
            puts("invalid");
            break;
        }
    }

    while (top != NULL) {
        struct node *item = top;
        top = item->next;
        free(item);
    }
    return status;
}
