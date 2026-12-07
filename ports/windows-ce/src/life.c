/* SPDX-License-Identifier: MIT */
#include "life.h"
#include <limits.h>
#if UINT_MAX != 4294967295U
#error TesseraGrid CE needs a 32-bit unsigned int
#endif
void life_clear(Life *g)
{
    int i;
    for (i = 0; i < LIFE_SIZE; ++i)
        g->cells[i] = g->next[i] = 0;
    g->generation = 0;
    g->population = 0;
}
int life_get(const Life *g, int x, int y)
{
    if (x < 0 || y < 0 || x >= LIFE_WIDTH || y >= LIFE_HEIGHT)
        return 0;
    return g->cells[y * LIFE_WIDTH + x] != 0;
}
void life_set(Life *g, int x, int y, int alive)
{
    int i;
    if (x < 0 || y < 0 || x >= LIFE_WIDTH || y >= LIFE_HEIGHT)
        return;
    i = y * LIFE_WIDTH + x;
    alive = alive != 0;
    if (g->cells[i] != alive) {
        if (alive) ++g->population;
        else --g->population;
        g->cells[i] = (unsigned char)alive;
    }
}
void life_step(Life *g)
{
    int x, y, dx, dy, xx, yy, n, i, alive;
    unsigned population = 0;
    for (y = 0; y < LIFE_HEIGHT; ++y) {
        for (x = 0; x < LIFE_WIDTH; ++x) {
            n = 0;
            for (dy = -1; dy <= 1; ++dy) {
                for (dx = -1; dx <= 1; ++dx) {
                    if (!dx && !dy) continue;
                    xx = x + dx;
                    yy = y + dy;
                    if (g->wrap) {
                        if (xx < 0) xx += LIFE_WIDTH;
                        if (xx >= LIFE_WIDTH) xx -= LIFE_WIDTH;
                        if (yy < 0) yy += LIFE_HEIGHT;
                        if (yy >= LIFE_HEIGHT) yy -= LIFE_HEIGHT;
                    }
                    n += life_get(g, xx, yy);
                }
            }
            i = y * LIFE_WIDTH + x;
            alive = (n == 3 || (n == 2 && g->cells[i]));
            g->next[i] = (unsigned char)alive;
            population += (unsigned)alive;
        }
    }
    for (i = 0; i < LIFE_SIZE; ++i) g->cells[i] = g->next[i];
    g->population = population;
    ++g->generation;
}
void life_random(Life *g, unsigned seed)
{
    int x, y;
    life_clear(g);
    if (!seed) seed = 1;
    for (y = 0; y < LIFE_HEIGHT; ++y) {
        for (x = 0; x < LIFE_WIDTH; ++x) {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            life_set(g, x, y, (seed & 3U) == 0);
        }
    }
}
void life_glider(Life *g, int x, int y)
{
    if (x < 0 || y < 0 || x > LIFE_WIDTH - 3 || y > LIFE_HEIGHT - 3)
        return;
    life_set(g, x+1, y, 1);
    life_set(g, x+2, y+1, 1);
    life_set(g, x, y+2, 1);
    life_set(g, x+1, y+2, 1);
    life_set(g, x+2, y+2, 1);
}
