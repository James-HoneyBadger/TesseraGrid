/* SPDX-License-Identifier: MIT */
#ifndef TESSERA_CE_LIFE_H
#define TESSERA_CE_LIFE_H
#define LIFE_WIDTH 96
#define LIFE_HEIGHT 32
#define LIFE_SIZE (LIFE_WIDTH * LIFE_HEIGHT)
typedef struct Life {
    unsigned char cells[LIFE_SIZE], next[LIFE_SIZE];
    unsigned long generation;
    unsigned population;
    int wrap;
} Life;
void life_clear(Life *g);
int life_get(const Life *g, int x, int y);
void life_set(Life *g, int x, int y, int alive);
void life_step(Life *g);
void life_random(Life *g, unsigned seed);
void life_glider(Life *g, int x, int y);
#endif
