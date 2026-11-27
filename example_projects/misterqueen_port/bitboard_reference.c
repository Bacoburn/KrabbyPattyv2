#include <stdio.h>

#include "bb.h"
#include "util.h"

static void emit(const char *operation, int square, bb argument, bb expected)
{
    printf("%s %d %llu %llu\n", operation, square, argument, expected);
}

static void sliding_cases(const char *name, int square, bb mask, bb (*attack)(int, bb))
{
    bb occupied = 0;
    do {
        emit(name, square, occupied, attack(square, occupied));
        occupied = (occupied - mask) & mask;
    } while (occupied != 0);
}

int main(void)
{
    bb *keys[] = {
        HASH_WHITE_PAWN, HASH_WHITE_KNIGHT, HASH_WHITE_BISHOP, HASH_WHITE_ROOK,
        HASH_WHITE_QUEEN, HASH_WHITE_KING,
        HASH_BLACK_PAWN, HASH_BLACK_KNIGHT, HASH_BLACK_BISHOP, HASH_BLACK_ROOK,
        HASH_BLACK_QUEEN, HASH_BLACK_KING,
    };

    bb_init();
    for (int square = 0; square < 64; ++square) {
        emit("knight", square, 0, BB_KNIGHT[square]);
        emit("king", square, 0, BB_KING[square]);
        sliding_cases("rook", square, BB_ROOK_6[square], bb_rook);
        sliding_cases("bishop", square, BB_BISHOP_6[square], bb_bishop);
        bb occupied = bb_random();
        emit("queen", square, occupied, bb_queen(square, occupied));
        for (size_t i = 0; i < sizeof keys / sizeof keys[0]; ++i) {
            bb piece = (i % 6) + 1 + (i >= 6 ? 16 : 0);
            emit("piece", square, piece, keys[i][square]);
        }
    }
    for (int rights = 0; rights < 16; ++rights)
        emit("castle", rights, 0, HASH_CASTLE[rights]);
    for (int file = 0; file < 8; ++file)
        emit("ep", file, 0, HASH_EP[file]);
    emit("side", 0, 0, HASH_COLOR);
    prng_seed(12345);
    for (int i = 0; i < 64; ++i)
        emit("prng", 0, 0, prng());
    return 0;
}
