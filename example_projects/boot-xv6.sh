#!/usr/bin/env bash
set -e

if [[ ${1:-} == --help ]]; then
  printf 'Usage: %s [QEMU_EXECUTABLE]\n' "$0"
  exit 0
fi
if [[ $# -gt 1 ]]; then
  printf 'Usage: %s [QEMU_EXECUTABLE]\n' "$0" >&2
  exit 2
fi

projects=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
images="$projects/generated/xv6_86/sys_exit"
for image in xv6.img fs.img; do
  if [[ ! -r "$images/$image" ]]; then
    printf 'Missing xv6 checkpoint image %s. Run translate-xv6.sh --through sys_exit first.\n' \
      "$images/$image" >&2
    exit 1
  fi
done

if ! qemu=$(command -v -- "${1:-qemu-system-i386}"); then
  if [[ -n ${1:-} ]] || ! qemu=$(command -v qemu-system-x86_64); then
    printf 'QEMU executable unavailable. Pass the path to your QEMU binary or wrapper.\n' >&2
    exit 1
  fi
fi

# QEMU uses a doubled comma to escape a comma in a drive option value.
drive_dir=${images//,/,,}
exec "$qemu" -machine pc,accel=tcg -m 512 -smp 2 -nographic -net none -snapshot \
  -drive "file=$drive_dir/xv6.img,index=0,media=disk,format=raw" \
  -drive "file=$drive_dir/fs.img,index=1,media=disk,format=raw"
