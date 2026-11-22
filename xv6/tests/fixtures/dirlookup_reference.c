#include <setjmp.h>
#include <stdio.h>

typedef unsigned int uint;
typedef unsigned short ushort;

#define DIRSIZ 14
#define T_DIR 1
#define MAX_ENTRIES 15

struct dirent {
    ushort inum;
    char name[DIRSIZ];
};

struct inode {
    int type;
    uint size;
    uint dev;
};

static struct dirent entries[MAX_ENTRIES];
static unsigned int short_entry;
static unsigned int read_count;
static unsigned int found_inode;
static struct inode found;
static jmp_buf failed_read;

int readi(struct inode *dp, char *out, uint offset, uint size);
struct inode *iget(uint dev, uint inum);
_Noreturn void panic(const char *message);
struct inode *dirlookup(struct inode *dp, char *name, uint *offset);

#include "dirlookup_upstream.inc"

int readi(struct inode *dp, char *out, uint offset, uint size)
{
    uint index = read_count++;
    if (size != sizeof(struct dirent) || offset != index * size ||
        offset >= dp->size || index == short_entry)
        return 0;
    const char *bytes = (const char *)&entries[index];
    for (uint i = 0; i < size; i++)
        out[i] = bytes[i];
    return size;
}

struct inode *iget(uint dev, uint inum)
{
    found.dev = dev;
    found_inode = inum;
    return &found;
}

_Noreturn void panic(const char *message)
{
    (void)message;
    longjmp(failed_read, 1);
}

static int check_case(unsigned int count, char *name)
{
    uint offset = 255;
    struct inode dir = {T_DIR, count * sizeof(struct dirent), 1};
    int status;
    if (setjmp(failed_read)) {
        status = 2;
        offset = 255;
    } else {
        status = dirlookup(&dir, name, &offset) != NULL;
    }
    return putchar(status) == EOF || putchar(offset) == EOF ||
           putchar(found_inode & 255) == EOF || putchar(found_inode >> 8) == EOF ||
           putchar(read_count) == EOF;
}

int main(void)
{
    int count;
    char name[DIRSIZ];
    while ((count = getchar()) != EOF) {
        int bad = getchar();
        if (count > MAX_ENTRIES || bad < 0 ||
            fread(name, 1, sizeof name, stdin) != sizeof name)
            return 1;
        short_entry = bad;
        read_count = 0;
        found_inode = 0;
        for (int i = 0; i < count; i++) {
            int low = getchar();
            int high = getchar();
            if (high < 0 || low < 0 ||
                fread(entries[i].name, 1, DIRSIZ, stdin) != DIRSIZ)
                return 1;
            entries[i].inum = low | (high << 8);
        }
        if (check_case(count, name))
            return 1;
    }
    return ferror(stdin) || fflush(stdout) == EOF;
}
