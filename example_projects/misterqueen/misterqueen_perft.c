#include <stdio.h>
#include <string.h>

#include "perft.h"

int main(int argc, char **argv)
{
    struct {
        const char *name;
        char fen[96];
        int depth;
        unsigned long long nodes;
    } cases[] = {
        {"start", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 4, 197281},
        {"kiwipete", "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 3, 97862},
        {"endgame", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, 43238},
        {"promotion", "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 4, 422333},
    };
    int failed = 0;

    if (argc == 2 && strcmp(argv[1], "--fixtures") == 0) {
        for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i)
            printf("%s\t%d\t%s\n", cases[i].name, cases[i].depth, cases[i].fen);
        return 0;
    }

    bb_init();
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
        Board board;
        board_load_fen(&board, cases[i].fen);
        unsigned long long nodes = perft(&board, cases[i].depth);
        printf("%s depth %d %llu\n", cases[i].name, cases[i].depth, nodes);
        if (nodes != cases[i].nodes) {
            fprintf(stderr, "%s expected %llu nodes\n", cases[i].name, cases[i].nodes);
            failed = 1;
        }
    }
    return failed;
}
