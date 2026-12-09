/* SPDX-License-Identifier: MIT */
#ifndef CLASSIC_H
#define CLASSIC_H
#define MAX_SIDE 512
#define MAX_CELLS (MAX_SIDE * MAX_SIDE)
enum {
    LIFE,
    HIGHLIFE,
    BRAIN,
    WIRE,
    ANT,
    CUSTOM,
    GENERATIONS,
    HEX,
    IMMIGRATION,
    RAINBOW,
    ELEMENTARY,
    MODES
};
typedef struct {
    unsigned w, h, mode, boundary, birth, survive, states, rule, row, ax, ay, heading;
    unsigned long gen, pop, seed;
    unsigned char cells[MAX_CELLS];
} Grid;
extern const char *mode_names[MODES];
void clear(Grid *g);
void reset(Grid *g, unsigned mode, unsigned w, unsigned h);
void step(Grid *g);
unsigned step_workers(Grid *g, unsigned workers);
void randomize(Grid *g, unsigned long seed, unsigned density);
void pattern(Grid *g, unsigned p);
unsigned maxstate(const Grid *g);
void recount(Grid *g);
int parse_rule(const char *s, unsigned *b, unsigned *v);
int save_grid(const Grid *g, const char *path);
int load_grid(Grid *g, const char *path);
#endif
