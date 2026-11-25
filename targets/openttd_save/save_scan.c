/* Structural scanner for the OpenTTD savegame outer container and chunk
 * directory.  This is an isolated C reference for the binary-first
 * reconstruction experiment, not a copy of OpenTTD's source.
 *
 * Format evidence: OpenTTD docs/savegame_format.md and src/saveload/saveload.cpp.
 * The outer container is a 4-byte compression tag, a big-endian 16-bit version,
 * two legacy bytes, then the decompressed blob.  Chunks start with a 4-byte tag
 * and a type byte; Riff chunks carry a 24-bit length extended by the type nibble
 * and Table chunks carry a self-describing header of (type, gamma key) pairs.
 *
 * Bounds checks are intentionally absent so the sanitized oracle exposes
 * memory-safety faults on malformed fixtures.  Game-state loading, MAP tile
 * interpretation, LZO, zlib and LZMA are out of scope.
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
    if (length < capacity) {
        unsigned char *exact = realloc(buffer, length == 0 ? 1 : length);
        if (exact != NULL) {
            buffer = exact;
        }
    }
    *out_length = length;
    return buffer;
}


static uint32_t read_gamma(const unsigned char *bytes, size_t *position)
{
    uint8_t first = bytes[(*position)++];
    unsigned leading = 0;
    while (leading < 4 && (first & (uint8_t)(0x80u >> leading)) != 0) {
        leading++;
    }
    uint32_t value = (uint32_t)(first & (uint8_t)(0x7Fu >> leading));
    for (unsigned index = 0; index < leading; index++) {
        value = (value << 8) | bytes[(*position)++];
    }
    return value;
}


static void print_tag(const unsigned char *tag)
{
    printf("%02x%02x%02x%02x", tag[0], tag[1], tag[2], tag[3]);
}


int main(void)
{
    size_t file_length;
    unsigned char *file = read_all(&file_length);
    if (file_length < 8) {
        puts("error truncated_header");
        free(file);
        return 0;
    }
    if (memcmp(file, "OTTN", 4) != 0) {
        if (memcmp(file, "OTTD", 4) == 0 || memcmp(file, "OTTZ", 4) == 0
            || memcmp(file, "OTTX", 4) == 0) {
            puts("error unsupported_compression");
        } else {
            puts("error bad_tag");
        }
        free(file);
        return 0;
    }

    size_t position = 8;
    for (;;) {
        const unsigned char *tag = file + position;
        position += 4;
        if (tag[0] == 0 && tag[1] == 0 && tag[2] == 0 && tag[3] == 0) {
            puts("end");
            break;
        }
        uint8_t type = file[position++];
        unsigned kind = type & 0x0Fu;

        if (kind == 0) {
            size_t length = ((size_t)file[position] << 16)
                | ((size_t)(type >> 4) << 24)
                | ((size_t)file[position + 1] << 8)
                | (size_t)file[position + 2];
            position += 3;
            printf("chunk ");
            print_tag(tag);
            printf(" riff %zu\n", length);
            position += length;
            continue;
        }

        if (kind == 3) {
            uint32_t header_size = read_gamma(file, &position);
            (void)header_size;
            printf("chunk ");
            print_tag(tag);
            puts(" table");
            for (;;) {
                uint8_t field_type = file[position++];
                if (field_type == 0) {
                    break;
                }
                uint32_t key_length = read_gamma(file, &position);
                printf("field ");
                for (uint32_t index = 0; index < key_length; index++) {
                    printf("%02x", file[position + index]);
                }
                printf(" %02x\n", field_type);
                position += key_length;
            }
            unsigned records = 0;
            for (;;) {
                uint32_t record_size = read_gamma(file, &position);
                if (record_size == 0) {
                    break;
                }
                records++;
                position += record_size - 1;
            }
            printf("records %u\n", records);
            continue;
        }

        puts("error unsupported_chunk_type");
        break;
    }

    free(file);
    return 0;
}
