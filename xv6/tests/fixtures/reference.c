#include <stdio.h>
#include <stddef.h>

void *xv6_memmove(void *dst, const void *src, unsigned int len);

int main(void)
{
    unsigned char buffer[255];
    unsigned char header[4];
    int size;

    // Each case sends [size, dst, src, len] followed by size raw bytes.
    while ((size = getchar()) != EOF) {
        header[0] = size;
        if (fread(header + 1, 1, 3, stdin) != 3 ||
            fread(buffer, 1, size, stdin) != (size_t)size)
            return 1;
        unsigned char *dst = buffer + header[1];
        unsigned char *src = buffer + header[2];
        if (xv6_memmove(dst, src, header[3]) != dst)
            return 2;
        if (fwrite(buffer, 1, size, stdout) != (size_t)size)
            return 1;
    }
    return ferror(stdin) || fflush(stdout) == EOF;
}
