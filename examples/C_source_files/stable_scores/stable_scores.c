/* Reads a count and up to 32 name/score pairs. Sorts them by descending
 * score, preserving input order among records with the same score. */

#include <stdio.h>
#include <stdlib.h>

struct record {
    char name[16];
    int score;
    size_t order;
};

static int compare_records(const void *left, const void *right)
{
    const struct record *a = left;
    const struct record *b = right;
    if (a->score != b->score)
        return (a->score < b->score) - (a->score > b->score);
    return (a->order > b->order) - (a->order < b->order);
}

int main(void)
{
    int count;
    if (scanf("%3d", &count) != 1 || count < 0 || count > 32) {
        puts("invalid");
        return 0;
    }

    struct record records[32];
    for (int i = 0; i < count; i++) {
        if (scanf("%15s %9d", records[i].name, &records[i].score) != 2) {
            puts("invalid");
            return 0;
        }
        records[i].order = (size_t)i;
    }

    qsort(records, (size_t)count, sizeof records[0], compare_records);
    for (int i = 0; i < count; i++)
        printf("%s %d\n", records[i].name, records[i].score);
    return 0;
}
