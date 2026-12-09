#include "analysis.h"
#include "classic.h"
#include "history.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
static Grid g, h;
static History history;
static Cycle cycle;
int main(void) {
    unsigned m, b, s, i, used;
    FILE *f;
    Metrics metrics;
    reset(&g, LIFE, 64, 64);
    pattern(&g, 1);
    step(&g);
    assert(g.pop == 3 && g.cells[31 * 64 + 32] && g.cells[33 * 64 + 32]);
    assert(parse_rule("B36/S23", &b, &s) && b == 72 && s == 12);
    assert(!parse_rule("B9/S23", &b, &s));
    for (m = 0; m < MODES; m++) {
        reset(&g, m, 64, 64);
        randomize(&g, 42, 25);
        h = g;
        for (i = 0; i < 8; i++) {
            step(&g);
            step(&h);
        }
        assert(!memcmp(&g, &h, sizeof(g)));
        assert(save_grid(&g, "classic-test.tgc"));
        assert(load_grid(&h, "classic-test.tgc"));
        assert(!memcmp(&g, &h, sizeof(g)));
    }
    reset(&g, ELEMENTARY, 64, 16);
    g.rule = 90;
    pattern(&g, 0);
    step(&g);
    assert(g.cells[64 + 31] == 1 && g.cells[64 + 32] == 0 && g.cells[64 + 33] == 1);
    reset(&g, GENERATIONS, 64, 64);
    g.cells[0] = 1;
    step(&g);
    assert(g.cells[0] == 2);
    step(&g);
    assert(g.cells[0] == 3);
    reset(&g, WIRE, 16, 16);
    g.cells[8 * 16 + 7] = 1;
    g.cells[8 * 16 + 8] = 3;
    g.cells[8 * 16 + 9] = 3;
    step(&g);
    assert(g.cells[8 * 16 + 7] == 2 && g.cells[8 * 16 + 8] == 1 && g.cells[8 * 16 + 9] == 3);
    step(&g);
    assert(g.cells[8 * 16 + 7] == 3 && g.cells[8 * 16 + 8] == 2 && g.cells[8 * 16 + 9] == 1);
    reset(&g, WIRE, 16, 16);
    g.cells[0] = 1;
    g.cells[1] = 2;
    g.cells[2] = 3;
    f = fopen("classic-test.tgc", "wb");
    assert(f);
    assert(fprintf(f, "TGC1\n16 16 3 0 8 12 8 110 0 8 8 0 0 1\n") > 0);
    assert(fwrite(g.cells, 1, 256, f) == 256);
    assert(!fclose(f));
    assert(load_grid(&h, "classic-test.tgc"));
    assert(h.cells[0] == 3 && h.cells[1] == 1 && h.cells[2] == 2);
    reset(&g, RAINBOW, 16, 16);
    for (i = 0; i < 256; ++i)
        g.cells[i] = (unsigned char)(i % 4);
    recount(&g);
    measure(&g, &metrics);
    assert(fabs(metrics.entropy - 2.0) < 1e-9 && metrics.population == 192);
    assert(metrics.min_x == 1 && metrics.max_x == 15 && metrics.min_y == 0 && metrics.max_y == 15);
    assert(history_push(&history, &g));
    h = g;
    step(&g);
    assert(history_push(&history, &g));
    assert(history_move(&history, &g, -1) && same_state(&g, &h));
    assert(history_move(&history, &g, 1) && g.gen == 1);
    assert(history_move(&history, &g, -1));
    clear(&g);
    assert(history_push(&history, &g));
    assert(!history_move(&history, &g, 1));
    history_clear(&history);
    reset(&g, ANT, 16, 16);
    h = g;
    h.heading = 1;
    assert(!same_state(&g, &h));
    reset(&g, LIFE, 64, 64);
    pattern(&g, 2);
    cycle_begin(&cycle, &g);
    step(&g);
    assert(cycle_observe(&cycle, &g) == 1);
    pattern(&g, 1);
    cycle_begin(&cycle, &g);
    for (i = 0; i < 8 && !cycle.period; ++i) {
        step(&g);
        cycle_observe(&cycle, &g);
    }
    assert(cycle.period == 2);
    for (m = 0; m < MODES; ++m)
        for (b = 0; b < 3; ++b) {
            reset(&g, m, 137, 131);
            g.boundary = b;
            randomize(&g, 42, 33);
            h = g;
            for (i = 0; i < 4; ++i) {
                step(&g);
                used = step_workers(&h, 2);
#ifdef _WIN32
                assert(used == (m == ANT || m == ELEMENTARY ? 1U : 2U));
#else
                assert(used == 1);
#endif
                assert(same_state(&g, &h) && g.gen == h.gen && g.pop == h.pop);
            }
        }
    puts("Cycle fixtures and single/two-worker equivalence passed.");
    remove("classic-test.tgc");
    puts("TesseraGrid 2000: all modes, determinism, sessions, Wireworld "
         "migration, entropy, "
         "history and auxiliary-state checks passed.");
    return 0;
}
