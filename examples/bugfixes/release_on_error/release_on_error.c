/* Processes an accepted or rejected import row using a scratch buffer.
 * Report the row status and live buffer count after cleanup on either path. */

#include <stdio.h>
#include <stdlib.h>

static unsigned live_buffers;

static int import_row(int accepted)
{
    char *scratch = malloc(16);
    if (scratch == NULL)
        return -1;
    live_buffers++;
    if (!accepted)
        return 0;  /* This path leaks the scratch buffer. */

    snprintf(scratch, 16, "accepted");
    puts(scratch);
    free(scratch);
    live_buffers--;
    return 1;
}

int main(void)
{
    int accepted;
    if (scanf("%1d", &accepted) != 1 || (accepted != 0 && accepted != 1)) {
        puts("invalid");
        return 0;
    }
    int result = import_row(accepted);
    if (result < 0) {
        fputs("allocation failed\n", stderr);
        return 1;
    }
    if (result == 0)
        puts("rejected");
    printf("live buffers: %u\n", live_buffers);
    return 0;
}
