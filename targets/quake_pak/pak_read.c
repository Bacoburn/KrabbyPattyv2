/* Legacy-style PAK directory reader, used as the C behavioral oracle.
 *
 * Format evidence: id-Software Quake WinQuake/common.c dpackheader_t and
 * dpackfile_t, and Quake 2 qcommon/files.c FS_LoadPackFile.  Header is 12
 * bytes: "PACK", little-endian directory offset, directory length.  Each
 * directory entry is 64 bytes: 56-byte name, little-endian position, length.
 *
 * This reader deliberately omits bounds checks that the hardened Rust
 * reconstruction must add.  Malformed fixtures therefore let the sanitized
 * oracle expose real memory-safety faults instead of silently defining them
 * away.  See README.md for the bipartite verdict policy.
 */

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>


static unsigned char *read_all(size_t *out_length)
{
    size_t capacity = 4096;
    size_t length = 0;
    unsigned char *buffer = malloc(capacity);
    if (buffer == NULL) {
        exit(2);
    }
    for (;;) {
        if (length == capacity) {
            capacity *= 2;
            unsigned char *grown = realloc(buffer, capacity);
            if (grown == NULL) {
                exit(2);
            }
            buffer = grown;
        }
        size_t count = fread(buffer + length, 1, capacity - length, stdin);
        length += count;
        if (count == 0) {
            break;
        }
    }
    *out_length = length;
    return buffer;
}


static uint32_t little_endian_u32(const unsigned char *bytes)
{
    return (uint32_t)bytes[0]
        | ((uint32_t)bytes[1] << 8)
        | ((uint32_t)bytes[2] << 16)
        | ((uint32_t)bytes[3] << 24);
}


int main(void)
{
    size_t file_length;
    unsigned char *file = read_all(&file_length);

    if (file_length < 12) {
        puts("error truncated_header");
        free(file);
        return 0;
    }
    if (memcmp(file, "PACK", 4) != 0) {
        puts("error bad_signature");
        free(file);
        return 0;
    }

    uint32_t directory_offset = little_endian_u32(file + 4);
    uint32_t directory_length = little_endian_u32(file + 8);
    size_t entry_count = directory_length / 64;
    unsigned char *directory = entry_count == 0 ? NULL : malloc(entry_count * 64);
    if (entry_count != 0 && directory == NULL) {
        free(file);
        return 2;
    }
    if (directory_length != 0) {
        memcpy(directory, file + directory_offset, directory_length);
    }

    for (size_t index = 0; index < entry_count; index++) {
        const unsigned char *entry = directory + index * 64;
        size_t name_length = strlen((const char *)entry);
        printf("entry %zu ", index);
        for (size_t byte = 0; byte < name_length; byte++) {
            printf("%02x", entry[byte]);
        }
        printf(" %u %u\n", little_endian_u32(entry + 56),
               little_endian_u32(entry + 60));
    }

    free(directory);
    free(file);
    return 0;
}
