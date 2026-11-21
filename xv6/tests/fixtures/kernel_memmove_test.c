#include "types.h"
#include "defs.h"

static void
check_move(const char *name, uchar *dst, const uchar *src, uint len,
           const uchar *buffer, const uchar *expected, uint size)
{
  if(memmove(dst, src, len) != dst || memcmp(buffer, expected, size) != 0){
    cprintf("Rust memmove self-test failed: %s\n", name);
    panic("memmove self-test");
  }
}

void
kernel_memmove_test(void)
{
  uchar right[] = {0, 1, 2, 3, 4, 5, 6, 7};
  uchar left[] = {0, 1, 2, 3, 4, 5, 6, 7};
  uchar other[] = {42, 43, 44};
  const uchar expect_right[] = {0, 1, 0, 1, 2, 3, 4, 5};
  const uchar expect_left[] = {2, 3, 4, 5, 6, 7, 6, 7};
  const uchar expect_other[] = {2, 3, 4};

  check_move("right overlap", right+2, right, 6, right, expect_right, sizeof right);
  check_move("left overlap", left, left+2, 6, left, expect_left, sizeof left);
  check_move("disjoint buffers", other, left, sizeof other, other, expect_other, sizeof other);
  check_move("same pointer", left, left, sizeof left, left, expect_left, sizeof left);
  check_move("zero length", left+sizeof left, left, 0, left, expect_left, sizeof left);
  cprintf("XV6_RUST_MEMMOVE_OK\n");
}
