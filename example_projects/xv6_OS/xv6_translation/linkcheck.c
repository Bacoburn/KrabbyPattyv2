#include "types.h"
#include "stat.h"
#include "fcntl.h"
#include "param.h"
#include "fs.h"
#include "user.h"

static void
require(int ok, const char *message)
{
  if(!ok){
    printf(2, "XV6_LINK_CHECKS_FAIL %s\n", message);
    exit();
  }
}

static void
check_create_open(void)
{
  const char *directory = "open-case";
  const char *value = "open-case/value";
  const char *device = "open-case/device";
  const char *created = "open-case/created";
  struct stat original, reopened;
  int fd, fds[NOFILE], count, i;
  int ends[2] = {-1, -1};
  char byte;

  require(mkdir(directory) == 0, "create open test directory");
  fd = open(directory, O_RDONLY);
  require(fd >= 0 && close(fd) == 0, "open directory read-only");
  require(open(directory, O_WRONLY) < 0 && open(directory, O_RDWR) < 0,
          "reject writable directory opens");
  require(open(directory, O_CREATE | O_RDONLY) < 0, "reject file create over directory");
  require(mknod(device, 1, 1) == 0, "create device inode");
  require(stat(device, &original) == 0 && original.type == T_DEV, "verify device inode type");
  require(open(device, O_CREATE | O_RDONLY) < 0, "reject file create over device");

  fd = open(value, O_CREATE | O_WRONLY);
  require(fd >= 0, "create write-only file");
  require(read(fd, &byte, 1) < 0 && write(fd, "x", 1) == 1, "write-only permissions");
  require(fstat(fd, &original) == 0 && close(fd) == 0, "record original inode");
  require(mkdir(value) < 0 && mknod(value, 1, 1) < 0, "reject nonfile create over file");
  fd = open(value, O_CREATE | O_RDONLY);
  require(fd >= 0 && fstat(fd, &reopened) == 0 && reopened.ino == original.ino,
          "reuse existing regular inode");
  require(read(fd, &byte, 1) == 1 && byte == 'x' && write(fd, "y", 1) < 0,
          "reopen preserves contents and read-only permissions");
  close(fd);
  fd = open(value, O_RDWR);
  require(fd >= 0 && read(fd, &byte, 1) == 1 && byte == 'x' && write(fd, "y", 1) == 1,
          "read-write permissions");
  close(fd);

  for(count = 0; count < NOFILE; count++){
    if((fd = open(value, O_RDONLY)) < 0)
      break;
    fds[count] = fd;
  }
  require(count > 1 && count < NOFILE, "reach descriptor limit");
  require(dup(fds[0]) == -1, "reject duplication with a full descriptor table");
  require(open(created, O_CREATE | O_WRONLY) < 0, "descriptor limit after creating inode");
  for(i = 0; i < NFILE; i++)
    require(open(value, O_RDONLY) < 0, "keep descriptor limit during repeated failures");
  fd = fds[count - 1];
  require(close(fd) == 0 && dup(fd) == -1 && dup(-1) == -1 && dup(NOFILE) == -1,
          "reject closed and out-of-range source descriptors");
  for(i = 0; i < NFILE; i++)
    require(pipe(ends) == -1 && ends[0] == -1 && ends[1] == -1,
            "roll back pipe creation when only one descriptor is free");
  require(dup(fds[0]) == fd, "reuse the descriptor after pipe rollback");
  for(i = 0; i < count; i++)
    close(fds[i]);
  require(pipe(ends) == 0 && close(ends[0]) == 0 && close(ends[1]) == 0,
          "create and close a pipe after repeated rollbacks");

  require(stat(created, &reopened) == 0 && reopened.type == T_FILE && reopened.size == 0,
          "reclaim file slots and preserve create before descriptor failure");
  require(unlink(created) == 0 && unlink(value) == 0 && unlink(device) == 0 && unlink(directory) == 0,
          "remove open test fixtures");
  printf(1, "XV6_OPEN_CHECKS_OK\n");
}

static void
read_prefix(int fd, char *buffer, int capacity, int count)
{
  int n;

  while(count > 0){
    n = count < capacity ? count : capacity;
    require(read(fd, buffer, n) == n, "read through the requested file prefix");
    count -= n;
  }
}

static void
check_buffer_pressure(const char *name, const char *data, int length)
{
  static char dirty[BSIZE * (NBUF + 1)];
  char buffer[BSIZE], byte;
  int status[2], pid, fd, offset, i, count;

  require(pipe(status) == 0, "synchronize buffer cache workers");
  require((pid = fork()) >= 0, "fork a reader during buffer cache pressure");
  if(pid == 0){
    close(status[0]);
    fd = open(name, O_RDONLY);
    require(fd >= 0 && read(fd, &byte, 1) == 1 && byte == 'p', "start reader on cached file");
    require(write(status[1], "s", 1) == 1, "notify buffer cache writer");
    for(offset = 0; offset < length; offset += count){
      count = read(fd, buffer, sizeof(buffer));
      require(count > 0 && count <= length - offset, "read under buffer cache pressure");
      for(i = 0; i < count; i++)
        require(buffer[i] == data[offset + i], "retain reader data while other blocks are logged");
    }
    require(read(fd, &byte, 1) == 0 && close(fd) == 0, "complete cache pressure reader");
    require(write(status[1], "y", 1) == 1, "report successful cache pressure read");
    close(status[1]);
    exit();
  }

  close(status[1]);
  require(read(status[0], &byte, 1) == 1 && byte == 's', "wait for cache pressure reader");
  memset(dirty, 'w', sizeof(dirty));
  fd = open("cache-pressure", O_CREATE | O_WRONLY);
  require(fd >= 0 && write(fd, dirty, sizeof(dirty)) == sizeof(dirty) && close(fd) == 0,
          "write more dirty blocks than the buffer cache holds");
  require(read(status[0], &byte, 1) == 1 && byte == 'y' && wait() == pid,
          "complete concurrent cache reads and writes");
  close(status[0]);
  printf(1, "XV6_BUFFER_CACHE_OK\n");

  fd = open(name, O_RDONLY);
  require(fd >= 0, "open a distinct file to displace the cached writes");
  read_prefix(fd, buffer, sizeof(buffer), length + 1);
  require(close(fd) == 0, "finish reading the eviction file");

  fd = open("cache-pressure", O_RDONLY);
  require(fd >= 0, "reopen the cache-pressure file after eviction");
  for(offset = 0; offset < sizeof(dirty); offset += sizeof(buffer)){
    require(read(fd, buffer, sizeof(buffer)) == sizeof(buffer), "reload a committed block from disk");
    for(i = 0; i < sizeof(buffer); i++)
      require(buffer[i] == 'w', "retain committed bytes after eviction");
  }
  require(read(fd, &byte, 1) == 0 && close(fd) == 0, "finish verifying reloaded bytes");
  require(unlink("cache-pressure") == 0, "remove cache pressure test file");
  printf(1, "XV6_BUFFER_DISK_OK\n");
}

static void
check_file_io(void)
{
  static char data[BSIZE * (LOGSIZE + 3) + 17];
  char buffer[257];
  const char *name = "io-case";
  const int boundary = NDIRECT * BSIZE;
  struct stat st;
  int fd, alias, ends[2], i, offset, n;

  for(i = 0; i < sizeof(data); i++)
    data[i] = i % 251;
  fd = open(name, O_CREATE | O_WRONLY);
  require(fd >= 0, "open large write target");
  alias = dup(fd);
  require(alias >= 0 && write(fd, "p", 1) == 1, "set unaligned shared write offset");
  require(write(alias, data, sizeof(data)) == sizeof(data), "write across log transactions");
  require(write(alias, data, 0) == 0, "zero-byte inode write");
  close(alias);
  close(fd);

  fd = open(name, O_RDONLY);
  require(fd >= 0, "open large read target");
  alias = dup(fd);
  require(alias >= 0 && read(fd, buffer, 1) == 1 && buffer[0] == 'p', "read file prefix");
  for(offset = 0; offset < sizeof(data); offset += n){
    n = read(offset % 2 == 0 ? alias : fd, buffer, sizeof(buffer));
    require(n > 0 && n <= sizeof(data) - offset, "read using shared file offset");
    for(i = 0; i < n; i++)
      require(buffer[i] == data[offset + i], "match multi-transaction write contents");
  }
  require(read(fd, buffer, 1) == 0 && read(alias, buffer, 1) == 0, "shared end of file");
  close(alias);
  close(fd);

  check_buffer_pressure(name, data, sizeof(data));

  fd = open(name, O_RDWR);
  require(fd >= 0, "open file to overwrite mapped blocks");
  read_prefix(fd, buffer, sizeof(buffer), boundary - 2);
  require(write(fd, "ABCD", 4) == 4, "overwrite the direct-to-indirect boundary");
  require(fstat(fd, &st) == 0 && st.size == sizeof(data) + 1, "retain file size after overwriting mapped blocks");
  close(fd);

  fd = open(name, O_RDONLY);
  require(fd >= 0, "reopen file after overwriting mapped blocks");
  read_prefix(fd, buffer, sizeof(buffer), boundary - 3);
  require(read(fd, buffer, 6) == 6 && buffer[0] == data[boundary - 4]
          && buffer[1] == 'A' && buffer[2] == 'B' && buffer[3] == 'C' && buffer[4] == 'D'
          && buffer[5] == data[boundary + 1], "read overwritten bytes and neighbors across the boundary");
  close(fd);
  require(unlink(name) == 0, "remove large write target");
  printf(1, "XV6_BLOCK_MAP_OK\n");

  require(pipe(ends) == 0, "create pipe");
  st.size = 123;
  require(fstat(ends[0], &st) == -1 && st.size == 123, "reject pipe metadata without writing output");
  require(write(ends[0], "x", 1) < 0 && read(ends[1], buffer, 1) < 0,
          "reject invalid pipe access directions");
  require(write(ends[1], "xy", 2) == 2 && read(ends[0], buffer, 2) == 2
          && buffer[0] == 'x' && buffer[1] == 'y', "transfer bytes using pipe descriptors");
  close(ends[1]);
  require(read(ends[0], buffer, 1) == 0, "pipe EOF after writer closes");
  close(ends[0]);
  printf(1, "XV6_IO_CHECKS_OK\n");
}

static void
check_inode_limits(void)
{
  enum { chunk = ((MAXOPBLOCKS - 1 - 1 - 2) / 2) * BSIZE };
  static char data[2 * chunk];
  const char *name = "inode-limit";
  const int limit = MAXFILE * BSIZE;
  struct stat st;
  int fd, left, n;

  fd = open(name, O_CREATE | O_WRONLY);
  require(fd >= 0, "open maximum size test file");
  for(left = limit - chunk; left > 0; left -= n){
    n = left < sizeof(data) ? left : sizeof(data);
    require(write(fd, data, n) == n, "approach maximum size across direct and indirect blocks");
  }

  data[chunk - 1] = 'z';
  require(write(fd, data, sizeof(data)) < 0, "reject the transaction beyond maximum file size");
  require(fstat(fd, &st) == 0 && st.size == limit, "retain the successful chunk before size rejection");
  require(write(fd, data, 1) < 0, "reject another byte after reaching maximum size");
  close(fd);

  fd = open(name, O_RDONLY);
  require(fd >= 0, "reopen maximum size test file");
  read_prefix(fd, data, sizeof(data), limit - 1);
  require(read(fd, data, 2) == 1 && data[0] == 'z', "clip a read at EOF and retain the last written byte");
  require(read(fd, data, 1) == 0, "return EOF after the last byte");
  close(fd);
  require(unlink(name) == 0, "remove maximum size test file");
  printf(1, "XV6_INODE_LIMITS_OK\n");
}

static void
check_block_reclamation(void)
{
  enum { batch = 4 * BSIZE };
  static char data[batch];
  const char *name = "reclaim-case";
  const int limit = MAXFILE * BSIZE;
  struct stat st;
  int cycle, fd, left, n;

  // The allocations across all cycles exceed the disk itself. Each file
  // crosses into indirect blocks and releases its storage on the last close.
  for(cycle = 0; cycle <= FSSIZE / MAXFILE; cycle++){
    fd = open(name, O_CREATE | O_RDWR);
    require(fd >= 0, "open block reclamation test file");
    require(fstat(fd, &st) == 0 && st.size == 0, "start with an empty inode on reuse");
    for(left = limit; left > 0; left -= n){
      n = left < batch ? left : batch;
      require(write(fd, data, n) == n, "allocate direct and indirect blocks after reclamation");
    }
    require(unlink(name) == 0, "unlink reclamation test file while open");
    require(fstat(fd, &st) == 0 && st.nlink == 0 && st.size == limit,
            "keep allocated blocks until the final close");
    require(close(fd) == 0, "close unlinked file and reclaim blocks");
  }
  printf(1, "XV6_BLOCK_RECLAIM_OK\n");
}

static void
check_inode_cache(void)
{
  enum { files = NINODE + 4 };
  char path[] = "cache-case/f00";
  struct stat first, second;
  int i, fd, other;
  char byte;

  require(mkdir("cache-case") == 0, "create inode cache test directory");
  for(i = 0; i < files; i++){
    path[sizeof(path) - 3] = '0' + i / 10;
    path[sizeof(path) - 2] = '0' + i % 10;
    byte = 'a' + i % 26;
    fd = open(path, O_CREATE | O_WRONLY);
    require(fd >= 0 && write(fd, &byte, 1) == 1 && close(fd) == 0,
            "create more persistent files than inode cache slots");
  }
  for(i = files - 1; i >= 0; i--){
    path[sizeof(path) - 3] = '0' + i / 10;
    path[sizeof(path) - 2] = '0' + i % 10;
    fd = open(path, O_RDONLY);
    other = open(path, O_RDONLY);
    require(fd >= 0 && other >= 0 && fstat(fd, &first) == 0 && fstat(other, &second) == 0
            && first.ino == second.ino && second.nlink == 1 && second.size == 1,
            "reuse the live inode across two opens");
    require(unlink(path) == 0 && close(fd) == 0, "unlink and close one reference");
    require(fstat(other, &second) == 0 && second.ino == first.ino && second.nlink == 0
            && read(other, &byte, 1) == 1 && byte == 'a' + i % 26,
            "retain metadata and data through the remaining reference");
    require(close(other) == 0, "release the last cached reference");
  }
  require(unlink("cache-case") == 0, "remove inode cache test directory");
  printf(1, "XV6_INODE_CACHE_OK\n");
}

static void
check_inherited_directory(void)
{
  struct stat original, observed;
  int start[2], reply[2], child;
  char byte;

  require(mkdir("cwd-ref") == 0 && chdir("cwd-ref") == 0,
          "enter directory before forking");
  require(stat(".", &original) == 0, "record inherited directory inode");
  require(pipe(start) == 0 && pipe(reply) == 0, "synchronize inherited directory check");
  child = fork();
  require(child >= 0, "fork with an inherited directory reference");
  if(child == 0){
    close(start[1]);
    close(reply[0]);
    require(read(start[0], &byte, 1) == 1, "wait for the parent to unlink the directory");
    require(stat(".", &observed) == 0 && observed.ino == original.ino
            && observed.type == T_DIR && observed.nlink == 0,
            "retain the unlinked working directory in the child");
    require(write(reply[1], "y", 1) == 1, "acknowledge the inherited directory");
    close(reply[1]);
    close(start[0]);
    exit();
  }

  close(start[0]);
  close(reply[1]);
  require(chdir("/") == 0 && unlink("cwd-ref") == 0, "unlink the child's working directory");
  require(mkdir("cwd-other") == 0 && stat("cwd-other", &observed) == 0
          && observed.ino != original.ino, "keep the inherited inode allocated while the child is alive");
  require(write(start[1], "x", 1) == 1 && read(reply[0], &byte, 1) == 1 && byte == 'y',
          "verify the child's remaining inode reference");
  close(start[1]);
  close(reply[0]);
  require(wait() == child, "wait for the child's final reference to drop");
  require(mkdir("cwd-reuse") == 0 && stat("cwd-reuse", &observed) == 0
          && observed.ino == original.ino, "reuse the inode after the child exits");
  require(unlink("cwd-reuse") == 0 && unlink("cwd-other") == 0,
          "remove inherited directory test fixtures");
  printf(1, "XV6_INODE_REFS_OK\n");
}

int
main(void)
{
  const char *directory = "link-case";
  const char *source = "link-case/.value";
  const char *alias = "link-case/alias";
  struct stat parent, entry;
  uint original_inode;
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
  original_inode = entry.ino;
  require(close(fd) == 0, "drop the last open inode reference");
  fd = open(source, O_RDONLY);
  require(fd >= 0 && fstat(fd, &entry) == 0 && entry.ino == original_inode
          && entry.type == T_FILE && entry.nlink == 2 && entry.size == 1,
          "reload inode type, link count, and size after reopening");

  require(unlink(source) == 0 && unlink(source) < 0, "remove only the existing name");
  require(stat(alias, &entry) == 0 && entry.nlink == 1, "remaining name after unlink");
  require(unlink(directory) < 0, "reject removal of non-empty parent");
  require(unlink(alias) == 0, "remove last name");
  require(fstat(fd, &entry) == 0 && entry.nlink == 0, "count after removing last name");
  require(read(fd, &byte, 1) == 1 && byte == 'x', "open file survives unlink");
  close(fd);

  fd = open(source, O_CREATE | O_RDWR);
  require(fd >= 0 && fstat(fd, &entry) == 0 && entry.ino == original_inode
          && entry.nlink == 1 && entry.size == 0, "reuse the freed inode with fresh metadata");
  require(read(fd, &byte, 1) == 0 && close(fd) == 0, "read EOF from the reused inode");
  require(unlink(source) == 0, "remove the reused inode");
  require(unlink(directory) == 0, "remove empty parent");
  printf(1, "XV6_INODE_METADATA_OK\n");

  check_create_open();
  check_file_io();
  check_inode_limits();
  check_block_reclamation();
  check_inode_cache();
  check_inherited_directory();
  printf(1, "XV6_LINK_CHECKS_OK\n");
  exit();
}
