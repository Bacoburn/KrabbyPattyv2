#include "types.h"
#include "defs.h"
#include "fs.h"

extern char *xv6_rust_skipelem(char *, char *);

static void
check_component(char *path, int offset, const char *expected, uint written)
{
  char buffer[DIRSIZ+2];
  char *name = buffer+1;
  char *next;
  uint i;

  memset(buffer, 'x', sizeof buffer);
  next = xv6_rust_skipelem(path, name);
  if(next != (offset < 0 ? 0 : path+offset))
    panic("skipelem return pointer");
  if(buffer[0] != 'x' || buffer[DIRSIZ+1] != 'x')
    panic("skipelem wrote outside name");
  for(i = 0; i < DIRSIZ; i++)
    if(name[i] != (i < written ? expected[i] : 'x'))
      panic("skipelem name bytes");
}

void
kernel_fs_test(void)
{
  check_component("", -1, "", 0);
  check_component("////", -1, "", 0);
  check_component("///a//bb", 6, "a", 2);
  check_component("a", 1, "a", 2);
  check_component("abcdefghijklmn/", 15, "abcdefghijklmn", DIRSIZ);
  check_component("abcdefghijklmnop/b", 17, "abcdefghijklmn", DIRSIZ);
  check_component("\377\200//b", 4, "\377\200", 3);
  check_component("/\000hidden", -1, "", 0);
  cprintf("XV6_RUST_FS_OK\n");
}
