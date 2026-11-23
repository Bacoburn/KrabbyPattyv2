/* Reads row count, column count, row index, and column index for a small grid.
 * Prints the cell count and the selected cell's one-based row-major value. */

#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    long long rows, columns, row, column;
    if (scanf("%18lld %18lld %18lld %18lld", &rows, &columns, &row, &column) != 4 ||
        rows <= 0 || columns <= 0 || rows > 64 / columns ||
        row < 0 || row >= rows || column < 0 || column >= columns) {
        puts("invalid");
        return 0;
    }

    size_t cells = (size_t)rows * (size_t)columns;
    unsigned int *grid = calloc(cells, sizeof *grid);
    if (grid == NULL) {
        fputs("allocation failed\n", stderr);
        return 1;
    }
    for (size_t i = 0; i < cells; i++)
        grid[i] = (unsigned int)i + 1;

    size_t index = (size_t)row * (size_t)columns + (size_t)column;
    printf("%zu %u\n", cells, grid[index]);
    free(grid);
    return 0;
}
