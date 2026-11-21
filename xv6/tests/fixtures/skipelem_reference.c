#include <stdio.h>

char *reference_skipelem(char *path, char *name);

int main(void)
{
    int size;
    while ((size = getchar()) != EOF) {
        char path[256];
        char name[14];
        if (fread(path, 1, size, stdin) != (size_t)size)
            return 1;
        path[size] = 0;
        for (int index = 0; index < 14; index++)
            name[index] = (char)0xa5;
        char *next = reference_skipelem(path, name);
        if (putchar(next ? (int)(next - path) : 255) == EOF ||
            fwrite(name, 1, sizeof name, stdout) != sizeof name)
            return 1;
    }
    return ferror(stdin) || fflush(stdout) == EOF;
}
