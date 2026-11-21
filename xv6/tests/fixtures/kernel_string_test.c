#include "types.h"
#include "defs.h"

extern void *memcpy(void*, const void*, uint);

static void
require(int condition, const char *name)
{
  if(!condition){
    cprintf("Rust string self-test failed: %s\n", name);
    panic("string self-test");
  }
}

static void
check_move(const char *name, uchar *dst, const uchar *src, uint len,
           const uchar *buffer, const uchar *expected, uint size)
{
  require(memmove(dst, src, len) == dst && memcmp(buffer, expected, size) == 0, name);
}

void
kernel_string_test(void)
{
  uchar right[] = {0, 1, 2, 3, 4, 5, 6, 7};
  uchar left[] = {0, 1, 2, 3, 4, 5, 6, 7};
  uchar other[] = {42, 43, 44};
  const uchar expect_right[] = {0, 1, 0, 1, 2, 3, 4, 5};
  const uchar expect_left[] = {2, 3, 4, 5, 6, 7, 6, 7};
  const uchar expect_other[] = {2, 3, 4};
  char padded[] = "xxxx";
  char truncated[] = "xxxx";
  char short_copy[] = "xxxx";
  uchar fill[] = {0, 1, 2, 3, 4};

  require(memcmp("\377x", "\001x", 2) == 254, "memcmp unsigned ordering");
  require(memcmp("aX", "aY", 1) == 0 && memcmp("aX", "aY", 2) == -1, "memcmp bound");
  require(memset(fill+1, 0x1ff, 3) == fill+1 &&
          memcmp(fill, "\000\377\377\377\004", 5) == 0, "memset truncation and bounds");

  check_move("right overlap", right+2, right, 6, right, expect_right, sizeof right);
  check_move("left overlap", left, left+2, 6, left, expect_left, sizeof left);
  check_move("disjoint buffers", other, left, sizeof other, other, expect_other, sizeof other);
  check_move("same pointer", left, left, sizeof left, left, expect_left, sizeof left);
  check_move("zero length", left+sizeof left, left, 0, left, expect_left, sizeof left);
  require(memcpy(fill+1, fill, 4) == fill+1 &&
          memcmp(fill, "\000\000\377\377\377", 5) == 0, "xv6 memcpy overlap");
  require(strncmp("aX", "aY", 1) == 0 && strncmp("a\000X", "a\000Y", 3) == 0 &&
          strncmp("\377", "\001", 1) == 254 && strncmp("a", "ab", 2) == -98, "strncmp");
  require(strncpy(padded, "a", 3) == padded &&
          memcmp(padded, "a\000\000x", 4) == 0, "strncpy padding");
  require(strncpy(padded, "abcde", 3) == padded &&
          memcmp(padded, "abcx", 4) == 0, "strncpy truncation");
  require(safestrcpy(truncated, "abcde", 3) == truncated &&
          memcmp(truncated, "ab\000x", 4) == 0, "safestrcpy truncation");
  require(safestrcpy(short_copy, "a", 4) == short_copy &&
          memcmp(short_copy, "a\000xx", 4) == 0, "safestrcpy leaves tail intact");
  require(safestrcpy(short_copy, "zz", 0) == short_copy &&
          memcmp(short_copy, "a\000xx", 4) == 0, "safestrcpy zero length");
  require(strlen("") == 0 && strlen("a\377b") == 3, "strlen");
  cprintf("XV6_RUST_STRING_OK\n");
}
