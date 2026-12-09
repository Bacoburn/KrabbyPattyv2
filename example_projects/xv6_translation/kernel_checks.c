#include "types.h"
#include "defs.h"
#include "fs.h"

#ifdef XV6_RUST_SKIPELEM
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
#endif

#ifdef XV6_RUST_DIRLOOKUP
extern int xv6_rust_dirlookup_test(void);
#endif

#ifdef XV6_RUST_DIRLINK
extern int xv6_rust_dirlink_test(void);

// LLVM can lower Rust's byte-array equality to bcmp.
int
bcmp(const void *left, const void *right, uint n)
{
  return memcmp(left, right, n);
}
#endif

#ifdef XV6_RUST_ISDIREMPTY
extern int xv6_rust_isdirempty_test(void);
#endif

#ifdef XV6_RUST_SYS_UNLINK
extern int xv6_rust_sys_unlink_test(void);
#endif

#ifdef XV6_RUST_SYS_LINK
extern int xv6_rust_sys_link_test(void);
#endif

#ifdef XV6_RUST_CREATE
extern int xv6_rust_create_test(void);
#endif

#ifdef XV6_RUST_SYS_OPEN
extern int xv6_rust_sys_open_test(void);
#endif

#ifdef XV6_RUST_FILEREAD
extern int xv6_rust_fileread_test(void);
#endif

#ifdef XV6_RUST_FILEWRITE
extern int xv6_rust_filewrite_test(void);
#endif

#ifdef XV6_RUST_READI
extern void xv6_rust_readi_test(void);
#endif

#ifdef XV6_RUST_WRITEI
extern void xv6_rust_writei_test(void);
#endif

#ifdef XV6_RUST_BMAP
extern void xv6_rust_bmap_test(void);
#endif

#ifdef XV6_RUST_ITRUNC
extern void xv6_rust_itrunc_test(void);
#endif

#ifdef XV6_RUST_BFREE
extern void xv6_rust_bfree_test(void);
#endif

#ifdef XV6_RUST_BALLOC
extern void xv6_rust_balloc_test(void);
#endif

#ifdef XV6_RUST_IALLOC
extern void xv6_rust_ialloc_test(void);
#endif

#ifdef XV6_RUST_IUPDATE
extern void xv6_rust_iupdate_test(void);
#endif

#ifdef XV6_RUST_ILOCK
extern void xv6_rust_ilock_test(void);
#endif

#ifdef XV6_RUST_IGET
extern void xv6_rust_iget_test(void);
#endif

#ifdef XV6_RUST_IDUP
extern void xv6_rust_idup_test(void);
#endif

#ifdef XV6_RUST_IPUT
extern void xv6_rust_iput_test(void);
#endif

#ifdef XV6_RUST_BGET
extern void xv6_rust_bget_test(void);
#endif

#ifdef XV6_RUST_BRELSE
extern void xv6_rust_brelse_test(void);
#endif

#ifdef XV6_RUST_BREAD
extern void xv6_rust_bread_test(void);
#endif

#ifdef XV6_RUST_BWRITE
extern void xv6_rust_bwrite_test(void);
#endif

#ifdef XV6_RUST_READ_HEAD
extern void xv6_rust_read_head_test(void);
#endif

#ifdef XV6_RUST_WRITE_HEAD
extern void xv6_rust_write_head_test(void);
#endif

#ifdef XV6_RUST_WRITE_LOG
extern void xv6_rust_write_log_test(void);
#endif

#ifdef XV6_RUST_INSTALL_TRANS
extern void xv6_rust_install_trans_test(void);
#endif

#ifdef XV6_RUST_LOG_WRITE
extern void xv6_rust_log_write_test(void);
#endif

#ifdef XV6_RUST_BEGIN_OP
extern void xv6_rust_begin_op_test(void);
#endif

#ifdef XV6_RUST_END_OP
extern void xv6_rust_end_op_test(void);
#endif

#ifdef XV6_RUST_COMMIT
extern void xv6_rust_commit_test(void);
#endif

#ifdef XV6_RUST_RECOVER_FROM_LOG
extern void xv6_rust_recover_from_log_test(void);
#endif

#ifdef XV6_RUST_INITLOG
extern void xv6_rust_initlog_test(void);
#endif

#ifdef XV6_RUST_FILEALLOC
extern void xv6_rust_filealloc_test(void);
#endif

#ifdef XV6_RUST_FILEDUP
extern void xv6_rust_filedup_test(void);
#endif

#ifdef XV6_RUST_FILECLOSE
extern void xv6_rust_fileclose_test(void);
#endif

#ifdef XV6_RUST_FILESTAT
extern void xv6_rust_filestat_test(void);
#endif

#ifdef XV6_RUST_FDALLOC
extern void xv6_rust_fdalloc_test(void);
#endif

#ifdef XV6_RUST_ARGFD
extern void xv6_rust_argfd_test(void);
#endif

#ifdef XV6_RUST_SYS_DUP
extern void xv6_rust_sys_dup_test(void);
#endif

#ifdef XV6_RUST_SYS_READ
extern void xv6_rust_sys_read_test(void);
#endif

#ifdef XV6_RUST_SYS_WRITE
extern void xv6_rust_sys_write_test(void);
#endif

#ifdef XV6_RUST_SYS_FSTAT
extern void xv6_rust_sys_fstat_test(void);
#endif

#ifdef XV6_RUST_SYS_CLOSE
extern void xv6_rust_sys_close_test(void);
#endif

#ifdef XV6_RUST_SYS_MKDIR
extern void xv6_rust_sys_mkdir_test(void);
#endif

#ifdef XV6_RUST_SYS_MKNOD
extern void xv6_rust_sys_mknod_test(void);
#endif

#ifdef XV6_RUST_SYS_CHDIR
extern void xv6_rust_sys_chdir_test(void);
#endif

#ifdef XV6_RUST_SYS_PIPE
extern void xv6_rust_sys_pipe_test(void);
#endif

#ifdef XV6_RUST_PIPECLOSE
extern void xv6_rust_pipeclose_test(void);
#endif

#ifdef XV6_RUST_PIPEALLOC
extern void xv6_rust_pipealloc_test(void);
#endif

#ifdef XV6_RUST_PIPEREAD
extern void xv6_rust_piperead_test(void);
#endif

#ifdef XV6_RUST_PIPEWRITE
extern void xv6_rust_pipewrite_test(void);
#endif

#ifdef XV6_RUST_KALLOC
extern void xv6_rust_kalloc_test(void);
#endif

#ifdef XV6_RUST_KFREE
extern void xv6_rust_kfree_test(void);
#endif

#ifdef XV6_RUST_FREERANGE
extern void xv6_rust_freerange_test(void);
#endif

#ifdef XV6_RUST_HOLDING
extern void xv6_rust_holding_test(void);
#endif

#ifdef XV6_RUST_PUSHCLI
extern void xv6_rust_pushcli_test(void);
#endif

#ifdef XV6_RUST_POPCLI
extern void xv6_rust_popcli_test(void);
#endif

#ifdef XV6_RUST_HOLDINGSLEEP
extern void xv6_rust_holdingsleep_test(void);
#endif

#ifdef XV6_RUST_ACQUIRESLEEP
extern void xv6_rust_acquiresleep_test(void);
#endif

#ifdef XV6_RUST_RELEASESLEEP
extern void xv6_rust_releasesleep_test(void);
#endif

#ifdef XV6_RUST_WALKPGDIR
extern void xv6_rust_walkpgdir_test(void);
#endif

#ifdef XV6_RUST_MAPPAGES
extern void xv6_rust_mappages_test(void);
#endif

#ifdef XV6_RUST_CLEARPTEU
extern void xv6_rust_clearpteu_test(void);
#endif

#ifdef XV6_RUST_UVA2KA
extern void xv6_rust_uva2ka_test(void);
#endif

#ifdef XV6_RUST_COPYOUT
extern void xv6_rust_copyout_test(void);
#endif

#ifdef XV6_RUST_LOADUVM
extern void xv6_rust_loaduvm_test(void);
#endif

#ifdef XV6_RUST_ALLOCUVM
extern void xv6_rust_allocuvm_test(void);
#endif

#ifdef XV6_RUST_DEALLOCUVM
extern void xv6_rust_deallocuvm_test(void);
#endif

#ifdef XV6_RUST_FREEVM
extern void xv6_rust_freevm_test(void);
#endif

#ifdef XV6_RUST_COPYUVM
extern void xv6_rust_copyuvm_test(void);
#endif

#ifdef XV6_RUST_SETUPKVM
extern void xv6_rust_setupkvm_test(void);
#endif

#ifdef XV6_RUST_GROWPROC
extern void xv6_rust_growproc_test(void);
#endif

#ifdef XV6_RUST_ALLOCPROC
extern void xv6_rust_allocproc_test(void);
#endif

#ifdef XV6_RUST_FORK
extern void xv6_rust_fork_test(void);
#endif

#ifdef XV6_RUST_WAIT
extern void xv6_rust_wait_test(void);
#endif

#ifdef XV6_RUST_WAKEUP1
extern void xv6_rust_wakeup1_test(void);
#endif

#ifdef XV6_RUST_KILL
extern void xv6_rust_kill_test(void);
#endif

#ifdef XV6_RUST_SCHED
extern void xv6_rust_sched_test(void);
#endif

#ifdef XV6_RUST_SCHEDULER
extern void xv6_rust_scheduler_test(void);
#endif

#ifdef XV6_RUST_SLEEP
extern void xv6_rust_sleep_test(void);
#endif

#ifdef XV6_RUST_EXIT
extern void xv6_rust_exit_test(void);
#endif

#ifdef XV6_RUST_SYS_SBRK
extern void xv6_rust_sys_sbrk_test(void);
#endif

#ifdef XV6_RUST_SYS_SLEEP
extern void xv6_rust_sys_sleep_test(void);
#endif

#ifdef XV6_RUST_SYS_KILL
extern void xv6_rust_sys_kill_test(void);
#endif

#ifdef XV6_RUST_WAKEUP
extern void xv6_rust_wakeup_test(void);
#endif

#ifdef XV6_RUST_YIELD
extern void xv6_rust_yield_test(void);
#endif

#ifdef XV6_RUST_MYPROC
extern void xv6_rust_myproc_test(void);
#endif

#ifdef XV6_RUST_SYS_UPTIME
extern void xv6_rust_sys_uptime_test(void);
#endif

#ifdef XV6_RUST_FETCHINT
extern void xv6_rust_fetchint_test(void);
#endif

#ifdef XV6_RUST_ARGINT
extern void xv6_rust_argint_test(void);
#endif

#ifdef XV6_RUST_ARGPTR
extern void xv6_rust_argptr_test(void);
#endif

#ifdef XV6_RUST_FETCHSTR
extern void xv6_rust_fetchstr_test(void);
#endif

#ifdef XV6_RUST_ARGSTR
extern void xv6_rust_argstr_test(void);
#endif

#ifdef XV6_RUST_SYSCALL
extern void xv6_rust_syscall_test(void);
#endif

#ifdef XV6_RUST_UARTGETC
extern void xv6_rust_uartgetc_test(void);
#endif

#ifdef XV6_RUST_UARTPUTC
extern void xv6_rust_uartputc_test(void);
#endif

#ifdef XV6_RUST_UARTINIT
extern void xv6_rust_uartinit_test(void);
#endif

#ifdef XV6_RUST_KBDGETC
extern void xv6_rust_kbdgetc_test(void);
#endif

#ifdef XV6_RUST_CGAPUTC
extern void xv6_rust_cgaputc_test(void);
#endif

#ifdef XV6_RUST_CONSPUTC
extern void xv6_rust_consputc_test(void);
#endif

#ifdef XV6_RUST_PRINTINT
extern void xv6_rust_printint_test(void);
#endif

#ifdef XV6_RUST_CONSOLEWRITE
extern void xv6_rust_consolewrite_test(void);
#endif

#ifdef XV6_RUST_CONSOLEREAD
extern void xv6_rust_consoleread_test(void);
#endif

#ifdef XV6_RUST_CONSOLEINTR
extern void xv6_rust_consoleintr_test(void);
#endif

#ifdef XV6_RUST_MEMSET
extern void xv6_rust_memset_test(void);
#endif

#ifdef XV6_RUST_MEMMOVE
extern void xv6_rust_memmove_test(void);
#endif

#ifdef XV6_RUST_MEMCPY
extern void xv6_rust_memcpy_test(void);
#endif

#ifdef XV6_RUST_STRLEN
extern void xv6_rust_strlen_test(void);
#endif

#ifdef XV6_RUST_MEMCMP
extern void xv6_rust_memcmp_test(void);
#endif

#ifdef XV6_RUST_STRNCMP
extern void xv6_rust_strncmp_test(void);
#endif

#ifdef XV6_RUST_STRNCPY
extern void xv6_rust_strncpy_test(void);
#endif

#ifdef XV6_RUST_SAFESTRCPY
extern void xv6_rust_safestrcpy_test(void);
#endif

#ifdef XV6_RUST_SYS_EXEC
extern void xv6_rust_sys_exec_test(void);
#endif

#ifdef XV6_RUST_EXEC
extern void xv6_rust_exec_test(void);
#endif

#ifdef XV6_RUST_MYCPU
extern void xv6_rust_mycpu_test(void);
#endif

#ifdef XV6_RUST_SEGINIT
extern void xv6_rust_seginit_test(void);
#endif

#ifdef XV6_RUST_KVMALLOC
extern void xv6_rust_kvmalloc_test(void);
#endif

#ifdef XV6_RUST_SWITCHKVM
extern void xv6_rust_switchkvm_test(void);
#endif

#ifdef XV6_RUST_SWITCHUVM
extern void xv6_rust_switchuvm_test(void);
#endif

#ifdef XV6_RUST_INITUVM
extern void xv6_rust_inituvm_test(void);
#endif

#ifdef XV6_RUST_USERINIT
extern void xv6_rust_userinit_test(void);
#endif

#ifdef XV6_RUST_FORKRET
extern void xv6_rust_forkret_test(void);
#endif

#ifdef XV6_RUST_TVINIT
extern void xv6_rust_tvinit_test(void);
#endif

#ifdef XV6_RUST_TRAP
extern void xv6_rust_trap_test(void);
#endif

#ifdef XV6_RUST_LAPICID
extern void xv6_rust_lapicid_test(void);
#endif

#ifdef XV6_RUST_LAPICEOI
extern void xv6_rust_lapiceoi_test(void);
#endif

#ifdef XV6_RUST_LAPICINIT
extern void xv6_rust_lapicinit_test(void);
#endif

#ifdef XV6_RUST_LAPICSTARTAP
extern void xv6_rust_lapicstartap_test(void);
#endif

#ifdef XV6_RUST_IOAPICINIT
extern void xv6_rust_ioapicinit_test(void);
#endif

#ifdef XV6_RUST_IOAPICENABLE
extern void xv6_rust_ioapicenable_test(void);
#endif

#ifdef XV6_RUST_PICINIT
extern void xv6_rust_picinit_test(void);
#endif

#ifdef XV6_RUST_IDEWAIT
extern void xv6_rust_idewait_test(void);
#endif

#ifdef XV6_RUST_IDEINIT
extern void xv6_rust_ideinit_test(void);
#endif

#ifdef XV6_RUST_IDESTART
extern void xv6_rust_idestart_test(void);
#endif

#ifdef XV6_RUST_IDEINTR
extern void xv6_rust_ideintr_test(void);
#endif

#ifdef XV6_RUST_IDERW
extern void xv6_rust_iderw_test(void);
#endif

#ifdef XV6_RUST_BINIT
extern void xv6_rust_binit_test(void);
#endif

#ifdef XV6_RUST_READSB
extern void xv6_rust_readsb_test(void);
#endif

#ifdef XV6_RUST_BZERO
extern void xv6_rust_bzero_test(void);
#endif

#ifdef XV6_RUST_IINIT
extern void xv6_rust_iinit_test(void);
#endif

#ifdef XV6_RUST_STATI
extern void xv6_rust_stati_test(void);
#endif

#ifdef XV6_RUST_KINIT1
extern void xv6_rust_kinit1_test(void);
#endif

#ifdef XV6_RUST_KINIT2
extern void xv6_rust_kinit2_test(void);
#endif

#ifdef XV6_RUST_INITSLEEPLOCK
extern void xv6_rust_initsleeplock_test(void);
#endif

#ifdef XV6_RUST_INITLOCK
extern void xv6_rust_initlock_test(void);
#endif

#ifdef XV6_RUST_ACQUIRE
extern void xv6_rust_acquire_test(void);
#endif

#ifdef XV6_RUST_RELEASE
extern void xv6_rust_release_test(void);
#endif

#ifdef XV6_RUST_IUNLOCK
extern void xv6_rust_iunlock_test(void);
#endif

#ifdef XV6_RUST_IUNLOCKPUT
extern void xv6_rust_iunlockput_test(void);
#endif

#ifdef XV6_RUST_NAMEI
extern void xv6_rust_namei_test(void);
#endif

#ifdef XV6_RUST_NAMEIPARENT
extern void xv6_rust_nameiparent_test(void);
#endif

#ifdef XV6_RUST_CONSOLEINIT
extern void xv6_rust_consoleinit_test(void);
#endif

#ifdef XV6_RUST_MPCHECKSUM
extern void xv6_rust_mpchecksum_test(void);
#endif

#ifdef XV6_RUST_MPSEARCH1
extern void xv6_rust_mpsearch1_test(void);
#endif

#ifdef XV6_RUST_MPSEARCH
extern void xv6_rust_mpsearch_test(void);
#endif

#ifdef XV6_RUST_MPCONFIG
extern void xv6_rust_mpconfig_test(void);
#endif

#ifdef XV6_RUST_MPINIT
extern void xv6_rust_mpinit_test(void);
#endif

#ifdef XV6_RUST_GETCALLERPCS
extern void xv6_rust_getcallerpcs_test(void);
#endif

#ifdef XV6_RUST_FILEINIT
extern void xv6_rust_fileinit_test(void);
#endif

#ifdef XV6_RUST_PINIT
extern void xv6_rust_pinit_test(void);
#endif

#ifdef XV6_RUST_STARTOTHERS
extern void xv6_rust_startothers_test(void);
#endif

#ifdef XV6_RUST_MPENTER
extern void xv6_rust_mpenter_test(void);
#endif

#ifdef XV6_RUST_MPMAIN
extern void xv6_rust_mpmain_test(void);
#endif

#ifdef XV6_RUST_KERNEL_MAIN
extern void xv6_rust_kernel_main_test(void);
#endif

#ifdef XV6_RUST_LAPICW
extern void xv6_rust_lapicw_test(void);
#endif

#ifdef XV6_RUST_IOAPICREAD
extern void xv6_rust_ioapicread_test(void);
#endif

#ifdef XV6_RUST_IOAPICWRITE
extern void xv6_rust_ioapicwrite_test(void);
#endif

#ifdef XV6_RUST_CMOS_READ
extern void xv6_rust_cmos_read_test(void);
#endif

#ifdef XV6_RUST_FILL_RTCDATE
extern void xv6_rust_fill_rtcdate_test(void);
#endif

#ifdef XV6_RUST_CMOSTIME
extern void xv6_rust_cmostime_test(void);
#endif

#ifdef XV6_RUST_IDTINIT
extern void xv6_rust_idtinit_test(void);
#endif

#ifdef XV6_RUST_KBDINTR
extern void xv6_rust_kbdintr_test(void);
#endif

#ifdef XV6_RUST_UARTINTR
extern void xv6_rust_uartintr_test(void);
#endif

#ifdef XV6_RUST_CPUID
extern void xv6_rust_cpuid_test(void);
#endif

#ifdef XV6_RUST_MICRODELAY
extern void xv6_rust_microdelay_test(void);
#endif

#ifdef XV6_RUST_CPRINTF
extern void xv6_rust_cprintf_test(void);
#endif

#ifdef XV6_RUST_PANIC
extern void xv6_rust_panic_test(void);
#endif

#ifdef XV6_RUST_PROCDUMP
extern void xv6_rust_procdump_test(void);
#endif

#ifdef XV6_RUST_SYS_FORK
extern void xv6_rust_sys_fork_test(void);
#endif

#ifdef XV6_RUST_SYS_WAIT
extern void xv6_rust_sys_wait_test(void);
#endif

#ifdef XV6_RUST_SYS_GETPID
extern void xv6_rust_sys_getpid_test(void);
#endif

#ifdef XV6_RUST_SYS_EXIT
extern void xv6_rust_sys_exit_test(void);
#endif

void
xv6_rust_checks(void)
{
  static const char *const names[] = {
    "", ".", "..", "abc", "ab", "a\000x", "a\000y",
    "abcdefghijklmn", "abcdefghijklmm", "\377", "\001"
  };
  uint i, j;
  for(i = 0; i < sizeof(names)/sizeof(names[0]); i++)
    for(j = 0; j < sizeof(names)/sizeof(names[0]); j++)
      if(namecmp(names[i], names[j]) != strncmp(names[i], names[j], DIRSIZ))
        panic("namecmp result");

#ifdef XV6_RUST_SKIPELEM
  check_component("", -1, "", 0);
  check_component("////", -1, "", 0);
  check_component("///a//bb", 6, "a", 2);
  check_component("a", 1, "a", 2);
  check_component("abcdefghijklmn/", 15, "abcdefghijklmn", DIRSIZ);
  check_component("abcdefghijklmnop/b", 17, "abcdefghijklmn", DIRSIZ);
  check_component("\377\200//b", 4, "\377\200", 3);
  check_component("/\000hidden", -1, "", 0);
#endif

#ifdef XV6_RUST_DIRLOOKUP
  if(!xv6_rust_dirlookup_test())
    panic("dirlookup result");
#endif

#ifdef XV6_RUST_DIRLINK
  if(!xv6_rust_dirlink_test())
    panic("dirlink result");
#endif

#ifdef XV6_RUST_ISDIREMPTY
  if(!xv6_rust_isdirempty_test())
    panic("isdirempty result");
#endif

#ifdef XV6_RUST_SYS_UNLINK
  if(!xv6_rust_sys_unlink_test())
    panic("sys_unlink result");
#endif

#ifdef XV6_RUST_SYS_LINK
  if(!xv6_rust_sys_link_test())
    panic("sys_link result");
#endif

#ifdef XV6_RUST_CREATE
  if(!xv6_rust_create_test())
    panic("create result");
#endif

#ifdef XV6_RUST_SYS_OPEN
  if(!xv6_rust_sys_open_test())
    panic("sys_open result");
#endif

#ifdef XV6_RUST_FILEREAD
  if(!xv6_rust_fileread_test())
    panic("fileread result");
#endif

#ifdef XV6_RUST_FILEWRITE
  if(!xv6_rust_filewrite_test())
    panic("filewrite result");
#endif

#ifdef XV6_RUST_READI
  xv6_rust_readi_test();
#endif

#ifdef XV6_RUST_WRITEI
  xv6_rust_writei_test();
#endif

#ifdef XV6_RUST_BMAP
  xv6_rust_bmap_test();
#endif

#ifdef XV6_RUST_ITRUNC
  xv6_rust_itrunc_test();
#endif

#ifdef XV6_RUST_BFREE
  xv6_rust_bfree_test();
#endif

#ifdef XV6_RUST_BALLOC
  xv6_rust_balloc_test();
#endif

#ifdef XV6_RUST_IALLOC
  xv6_rust_ialloc_test();
#endif

#ifdef XV6_RUST_IUPDATE
  xv6_rust_iupdate_test();
#endif

#ifdef XV6_RUST_ILOCK
  xv6_rust_ilock_test();
#endif

#ifdef XV6_RUST_IGET
  xv6_rust_iget_test();
#endif

#ifdef XV6_RUST_IDUP
  xv6_rust_idup_test();
#endif

#ifdef XV6_RUST_IPUT
  xv6_rust_iput_test();
#endif

#ifdef XV6_RUST_BGET
  xv6_rust_bget_test();
#endif

#ifdef XV6_RUST_BRELSE
  xv6_rust_brelse_test();
#endif

#ifdef XV6_RUST_BREAD
  xv6_rust_bread_test();
#endif

#ifdef XV6_RUST_BWRITE
  xv6_rust_bwrite_test();
#endif

#ifdef XV6_RUST_READ_HEAD
  xv6_rust_read_head_test();
#endif

#ifdef XV6_RUST_WRITE_HEAD
  xv6_rust_write_head_test();
#endif

#ifdef XV6_RUST_WRITE_LOG
  xv6_rust_write_log_test();
#endif

#ifdef XV6_RUST_INSTALL_TRANS
  xv6_rust_install_trans_test();
#endif

#ifdef XV6_RUST_LOG_WRITE
  xv6_rust_log_write_test();
#endif

#ifdef XV6_RUST_BEGIN_OP
  xv6_rust_begin_op_test();
#endif

#ifdef XV6_RUST_END_OP
  xv6_rust_end_op_test();
#endif

#ifdef XV6_RUST_COMMIT
  xv6_rust_commit_test();
#endif

#ifdef XV6_RUST_RECOVER_FROM_LOG
  xv6_rust_recover_from_log_test();
#endif

#ifdef XV6_RUST_INITLOG
  xv6_rust_initlog_test();
#endif

#ifdef XV6_RUST_FILEALLOC
  xv6_rust_filealloc_test();
#endif

#ifdef XV6_RUST_FILEDUP
  xv6_rust_filedup_test();
#endif

#ifdef XV6_RUST_FILECLOSE
  xv6_rust_fileclose_test();
#endif

#ifdef XV6_RUST_FILESTAT
  xv6_rust_filestat_test();
#endif

#ifdef XV6_RUST_FDALLOC
  xv6_rust_fdalloc_test();
#endif

#ifdef XV6_RUST_ARGFD
  xv6_rust_argfd_test();
#endif

#ifdef XV6_RUST_SYS_DUP
  xv6_rust_sys_dup_test();
#endif

#ifdef XV6_RUST_SYS_READ
  xv6_rust_sys_read_test();
#endif

#ifdef XV6_RUST_SYS_WRITE
  xv6_rust_sys_write_test();
#endif

#ifdef XV6_RUST_SYS_FSTAT
  xv6_rust_sys_fstat_test();
#endif

#ifdef XV6_RUST_SYS_CLOSE
  xv6_rust_sys_close_test();
#endif

#ifdef XV6_RUST_SYS_MKDIR
  xv6_rust_sys_mkdir_test();
#endif

#ifdef XV6_RUST_SYS_MKNOD
  xv6_rust_sys_mknod_test();
#endif

#ifdef XV6_RUST_SYS_CHDIR
  xv6_rust_sys_chdir_test();
#endif

#ifdef XV6_RUST_SYS_PIPE
  xv6_rust_sys_pipe_test();
#endif

#ifdef XV6_RUST_PIPECLOSE
  xv6_rust_pipeclose_test();
#endif

#ifdef XV6_RUST_PIPEALLOC
  xv6_rust_pipealloc_test();
#endif

#ifdef XV6_RUST_PIPEREAD
  xv6_rust_piperead_test();
#endif

#ifdef XV6_RUST_PIPEWRITE
  xv6_rust_pipewrite_test();
#endif

#ifdef XV6_RUST_KALLOC
  xv6_rust_kalloc_test();
#endif

#ifdef XV6_RUST_KFREE
  xv6_rust_kfree_test();
#endif

#ifdef XV6_RUST_FREERANGE
  xv6_rust_freerange_test();
#endif

#ifdef XV6_RUST_HOLDING
  xv6_rust_holding_test();
#endif

#ifdef XV6_RUST_PUSHCLI
  xv6_rust_pushcli_test();
#endif

#ifdef XV6_RUST_POPCLI
  xv6_rust_popcli_test();
#endif

#ifdef XV6_RUST_HOLDINGSLEEP
  xv6_rust_holdingsleep_test();
#endif

#ifdef XV6_RUST_ACQUIRESLEEP
  xv6_rust_acquiresleep_test();
#endif

#ifdef XV6_RUST_RELEASESLEEP
  xv6_rust_releasesleep_test();
#endif

#ifdef XV6_RUST_WALKPGDIR
  xv6_rust_walkpgdir_test();
#endif

#ifdef XV6_RUST_MAPPAGES
  xv6_rust_mappages_test();
#endif

#ifdef XV6_RUST_CLEARPTEU
  xv6_rust_clearpteu_test();
#endif

#ifdef XV6_RUST_UVA2KA
  xv6_rust_uva2ka_test();
#endif

#ifdef XV6_RUST_COPYOUT
  xv6_rust_copyout_test();
#endif

#ifdef XV6_RUST_LOADUVM
  xv6_rust_loaduvm_test();
#endif

#ifdef XV6_RUST_ALLOCUVM
  xv6_rust_allocuvm_test();
#endif

#ifdef XV6_RUST_DEALLOCUVM
  xv6_rust_deallocuvm_test();
#endif

#ifdef XV6_RUST_FREEVM
  xv6_rust_freevm_test();
#endif

#ifdef XV6_RUST_COPYUVM
  xv6_rust_copyuvm_test();
#endif

#ifdef XV6_RUST_SETUPKVM
  xv6_rust_setupkvm_test();
#endif

#ifdef XV6_RUST_GROWPROC
  xv6_rust_growproc_test();
#endif

#ifdef XV6_RUST_ALLOCPROC
  xv6_rust_allocproc_test();
#endif

#ifdef XV6_RUST_FORK
  xv6_rust_fork_test();
#endif

#ifdef XV6_RUST_WAIT
  xv6_rust_wait_test();
#endif

#ifdef XV6_RUST_WAKEUP1
  xv6_rust_wakeup1_test();
#endif

#ifdef XV6_RUST_KILL
  xv6_rust_kill_test();
#endif

#ifdef XV6_RUST_SCHED
  xv6_rust_sched_test();
#endif

#ifdef XV6_RUST_SCHEDULER
  xv6_rust_scheduler_test();
#endif

#ifdef XV6_RUST_SLEEP
  xv6_rust_sleep_test();
#endif

#ifdef XV6_RUST_EXIT
  xv6_rust_exit_test();
#endif

#ifdef XV6_RUST_SYS_SBRK
  xv6_rust_sys_sbrk_test();
#endif

#ifdef XV6_RUST_SYS_SLEEP
  xv6_rust_sys_sleep_test();
#endif

#ifdef XV6_RUST_SYS_KILL
  xv6_rust_sys_kill_test();
#endif

#ifdef XV6_RUST_WAKEUP
  xv6_rust_wakeup_test();
#endif

#ifdef XV6_RUST_YIELD
  xv6_rust_yield_test();
#endif

#ifdef XV6_RUST_MYPROC
  xv6_rust_myproc_test();
#endif

#ifdef XV6_RUST_SYS_UPTIME
  xv6_rust_sys_uptime_test();
#endif

#ifdef XV6_RUST_FETCHINT
  xv6_rust_fetchint_test();
#endif

#ifdef XV6_RUST_ARGINT
  xv6_rust_argint_test();
#endif

#ifdef XV6_RUST_ARGPTR
  xv6_rust_argptr_test();
#endif

#ifdef XV6_RUST_FETCHSTR
  xv6_rust_fetchstr_test();
#endif

#ifdef XV6_RUST_ARGSTR
  xv6_rust_argstr_test();
#endif

#ifdef XV6_RUST_SYSCALL
  xv6_rust_syscall_test();
#endif

#ifdef XV6_RUST_UARTGETC
  xv6_rust_uartgetc_test();
#endif

#ifdef XV6_RUST_UARTPUTC
  xv6_rust_uartputc_test();
#endif

#ifdef XV6_RUST_UARTINIT
  xv6_rust_uartinit_test();
#endif

#ifdef XV6_RUST_KBDGETC
  xv6_rust_kbdgetc_test();
#endif

#ifdef XV6_RUST_CGAPUTC
  xv6_rust_cgaputc_test();
#endif

#ifdef XV6_RUST_CONSPUTC
  xv6_rust_consputc_test();
#endif

#ifdef XV6_RUST_PRINTINT
  xv6_rust_printint_test();
#endif

#ifdef XV6_RUST_CONSOLEWRITE
  xv6_rust_consolewrite_test();
#endif

#ifdef XV6_RUST_CONSOLEREAD
  xv6_rust_consoleread_test();
#endif

#ifdef XV6_RUST_CONSOLEINTR
  xv6_rust_consoleintr_test();
#endif

#ifdef XV6_RUST_MEMSET
  xv6_rust_memset_test();
#endif

#ifdef XV6_RUST_MEMMOVE
  xv6_rust_memmove_test();
#endif

#ifdef XV6_RUST_MEMCPY
  xv6_rust_memcpy_test();
#endif

#ifdef XV6_RUST_STRLEN
  xv6_rust_strlen_test();
#endif

#ifdef XV6_RUST_MEMCMP
  xv6_rust_memcmp_test();
#endif

#ifdef XV6_RUST_STRNCMP
  xv6_rust_strncmp_test();
#endif

#ifdef XV6_RUST_STRNCPY
  xv6_rust_strncpy_test();
#endif

#ifdef XV6_RUST_SAFESTRCPY
  xv6_rust_safestrcpy_test();
#endif

#ifdef XV6_RUST_SYS_EXEC
  xv6_rust_sys_exec_test();
#endif

#ifdef XV6_RUST_EXEC
  xv6_rust_exec_test();
#endif

#ifdef XV6_RUST_MYCPU
  xv6_rust_mycpu_test();
#endif

#ifdef XV6_RUST_SEGINIT
  xv6_rust_seginit_test();
#endif

#ifdef XV6_RUST_KVMALLOC
  xv6_rust_kvmalloc_test();
#endif

#ifdef XV6_RUST_SWITCHKVM
  xv6_rust_switchkvm_test();
#endif

#ifdef XV6_RUST_SWITCHUVM
  xv6_rust_switchuvm_test();
#endif

#ifdef XV6_RUST_INITUVM
  xv6_rust_inituvm_test();
#endif

#ifdef XV6_RUST_USERINIT
  xv6_rust_userinit_test();
#endif

#ifdef XV6_RUST_FORKRET
  xv6_rust_forkret_test();
#endif

#ifdef XV6_RUST_TVINIT
  xv6_rust_tvinit_test();
#endif

#ifdef XV6_RUST_TRAP
  xv6_rust_trap_test();
#endif

#ifdef XV6_RUST_LAPICID
  xv6_rust_lapicid_test();
#endif

#ifdef XV6_RUST_LAPICEOI
  xv6_rust_lapiceoi_test();
#endif

#ifdef XV6_RUST_LAPICINIT
  xv6_rust_lapicinit_test();
#endif

#ifdef XV6_RUST_LAPICSTARTAP
  xv6_rust_lapicstartap_test();
#endif

#ifdef XV6_RUST_IOAPICINIT
  xv6_rust_ioapicinit_test();
#endif

#ifdef XV6_RUST_IOAPICENABLE
  xv6_rust_ioapicenable_test();
#endif

#ifdef XV6_RUST_PICINIT
  xv6_rust_picinit_test();
#endif

#ifdef XV6_RUST_IDEWAIT
  xv6_rust_idewait_test();
#endif

#ifdef XV6_RUST_IDEINIT
  xv6_rust_ideinit_test();
#endif

#ifdef XV6_RUST_IDESTART
  xv6_rust_idestart_test();
#endif

#ifdef XV6_RUST_IDEINTR
  xv6_rust_ideintr_test();
#endif

#ifdef XV6_RUST_IDERW
  xv6_rust_iderw_test();
#endif

#ifdef XV6_RUST_BINIT
  xv6_rust_binit_test();
#endif

#ifdef XV6_RUST_READSB
  xv6_rust_readsb_test();
#endif

#ifdef XV6_RUST_BZERO
  xv6_rust_bzero_test();
#endif

#ifdef XV6_RUST_IINIT
  xv6_rust_iinit_test();
#endif

#ifdef XV6_RUST_STATI
  xv6_rust_stati_test();
#endif

#ifdef XV6_RUST_KINIT1
  xv6_rust_kinit1_test();
#endif

#ifdef XV6_RUST_KINIT2
  xv6_rust_kinit2_test();
#endif

#ifdef XV6_RUST_INITSLEEPLOCK
  xv6_rust_initsleeplock_test();
#endif

#ifdef XV6_RUST_INITLOCK
  xv6_rust_initlock_test();
#endif

#ifdef XV6_RUST_ACQUIRE
  xv6_rust_acquire_test();
#endif

#ifdef XV6_RUST_RELEASE
  xv6_rust_release_test();
#endif

#ifdef XV6_RUST_IUNLOCK
  xv6_rust_iunlock_test();
#endif

#ifdef XV6_RUST_IUNLOCKPUT
  xv6_rust_iunlockput_test();
#endif

#ifdef XV6_RUST_NAMEI
  xv6_rust_namei_test();
#endif

#ifdef XV6_RUST_NAMEIPARENT
  xv6_rust_nameiparent_test();
#endif

#ifdef XV6_RUST_CONSOLEINIT
  xv6_rust_consoleinit_test();
#endif

#ifdef XV6_RUST_MPCHECKSUM
  xv6_rust_mpchecksum_test();
#endif

#ifdef XV6_RUST_MPSEARCH1
  xv6_rust_mpsearch1_test();
#endif

#ifdef XV6_RUST_MPSEARCH
  xv6_rust_mpsearch_test();
#endif

#ifdef XV6_RUST_MPCONFIG
  xv6_rust_mpconfig_test();
#endif

#ifdef XV6_RUST_MPINIT
  xv6_rust_mpinit_test();
#endif

#ifdef XV6_RUST_GETCALLERPCS
  xv6_rust_getcallerpcs_test();
#endif

#ifdef XV6_RUST_FILEINIT
  xv6_rust_fileinit_test();
#endif

#ifdef XV6_RUST_PINIT
  xv6_rust_pinit_test();
#endif

#ifdef XV6_RUST_STARTOTHERS
  xv6_rust_startothers_test();
#endif

#ifdef XV6_RUST_MPENTER
  xv6_rust_mpenter_test();
#endif

#ifdef XV6_RUST_MPMAIN
  xv6_rust_mpmain_test();
#endif

#ifdef XV6_RUST_KERNEL_MAIN
  xv6_rust_kernel_main_test();
#endif

#ifdef XV6_RUST_LAPICW
  xv6_rust_lapicw_test();
#endif

#ifdef XV6_RUST_IOAPICREAD
  xv6_rust_ioapicread_test();
#endif

#ifdef XV6_RUST_IOAPICWRITE
  xv6_rust_ioapicwrite_test();
#endif

#ifdef XV6_RUST_CMOS_READ
  xv6_rust_cmos_read_test();
#endif

#ifdef XV6_RUST_FILL_RTCDATE
  xv6_rust_fill_rtcdate_test();
#endif

#ifdef XV6_RUST_CMOSTIME
  xv6_rust_cmostime_test();
#endif

#ifdef XV6_RUST_IDTINIT
  xv6_rust_idtinit_test();
#endif

#ifdef XV6_RUST_KBDINTR
  xv6_rust_kbdintr_test();
#endif

#ifdef XV6_RUST_UARTINTR
  xv6_rust_uartintr_test();
#endif

#ifdef XV6_RUST_CPUID
  xv6_rust_cpuid_test();
#endif

#ifdef XV6_RUST_MICRODELAY
  xv6_rust_microdelay_test();
#endif

#ifdef XV6_RUST_CPRINTF
  xv6_rust_cprintf_test();
#endif

#ifdef XV6_RUST_PANIC
  xv6_rust_panic_test();
#endif

#ifdef XV6_RUST_PROCDUMP
  xv6_rust_procdump_test();
#endif

#ifdef XV6_RUST_SYS_FORK
  xv6_rust_sys_fork_test();
#endif

#ifdef XV6_RUST_SYS_WAIT
  xv6_rust_sys_wait_test();
#endif

#ifdef XV6_RUST_SYS_GETPID
  xv6_rust_sys_getpid_test();
#endif

#ifdef XV6_RUST_SYS_EXIT
  xv6_rust_sys_exit_test();
#endif

  cprintf("XV6_RUST_CHECKS_OK\n");
}
