#include "types.h"
#include "stat.h"
#include "fcntl.h"
#include "user.h"

static void
require(int ok, const char *message)
{
  if(!ok){
    printf(2, "XV6_LINK_CHECKS_FAIL %s\n", message);
    exit();
  }
}

int
main(void)
{
  const char *directory = "link-case";
  const char *source = "link-case/.value";
  const char *alias = "link-case/alias";
  struct stat parent, entry;
  int fd;
  char byte;

  require(mkdir(directory) == 0, "create parent directory");
  require(mkdir("link-case/sub") == 0, "create child directory");
  require(stat(directory, &parent) == 0 && parent.nlink == 2,
          "parent count after mkdir");
  require(unlink("link-case/.") < 0 && unlink("link-case/sub/..") < 0,
          "reject reserved directory names");
  require(link("link-case/sub", "link-case/dir-alias") < 0, "reject directory hard link");
  require(stat("link-case/sub", &entry) == 0 && entry.nlink == 1,
          "directory count after rejected hard link");
  require(unlink("link-case/sub") == 0, "unlink empty child directory");
  require(stat(directory, &parent) == 0 && parent.nlink == 1,
          "parent count after removing child directory");

  fd = open(source, O_CREATE | O_RDWR);
  require(fd >= 0 && write(fd, "x", 1) == 1, "create source file");
  close(fd);
  fd = open(source, O_RDONLY);
  require(fd >= 0, "open source file");
  require(link("link-case/missing", alias) < 0, "reject missing source");
  require(link(source, "link-case/missing/alias") < 0, "reject missing destination parent");
  require(fstat(fd, &entry) == 0 && entry.nlink == 1, "rollback after missing destination");
  require(link(source, alias) == 0, "create hard link");
  require(fstat(fd, &entry) == 0 && entry.nlink == 2, "count after creating hard link");
  require(stat(alias, &parent) == 0 && parent.ino == entry.ino, "alias refers to source inode");
  require(link(source, alias) < 0, "reject duplicate hard link");
  require(fstat(fd, &entry) == 0 && entry.nlink == 2, "rollback after duplicate hard link");

  require(unlink(source) == 0 && unlink(source) < 0, "remove only the existing name");
  require(stat(alias, &entry) == 0 && entry.nlink == 1, "remaining name after unlink");
  require(unlink(directory) < 0, "reject removal of non-empty parent");
  require(unlink(alias) == 0, "remove last name");
  require(fstat(fd, &entry) == 0 && entry.nlink == 0, "count after removing last name");
  require(read(fd, &byte, 1) == 1 && byte == 'x', "open file survives unlink");
  close(fd);
  require(unlink(directory) == 0, "remove empty parent");

  printf(1, "XV6_LINK_CHECKS_OK\n");
  exit();
}
