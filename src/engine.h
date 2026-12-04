/* SPDX-License-Identifier: GPL-3.0-only */
#ifndef TG_ENGINE_H
#define TG_ENGINE_H
#include <stdint.h>
#define TG_N 64u
#define TG_BYTES (TG_N*TG_N/8u)
typedef struct { uint8_t cells[TG_BYTES], next[TG_BYTES]; uint32_t generation, population; uint16_t birth, survive; uint8_t wrap; } tg_grid;
static inline unsigned tg_get(const tg_grid *g,unsigned x,unsigned y) {
    if(x>=TG_N || y>=TG_N) return 0;
    unsigned i=y*TG_N+x; return (g->cells[i>>3]>>(i&7u))&1u;
}
static inline void tg_set(tg_grid *g,unsigned x,unsigned y,unsigned v) {
    if(x>=TG_N || y>=TG_N) return;
    unsigned i=y*TG_N+x, old=tg_get(g,x,y); v=!!v;
    if(v) g->cells[i>>3]|=(uint8_t)(1u<<(i&7u));
    else g->cells[i>>3]&=(uint8_t)~(1u<<(i&7u));
    if(v>old) ++g->population; else if(v<old) --g->population;
}
static inline void tg_clear(tg_grid *g) {
    for(unsigned i=0;i<TG_BYTES;++i) g->cells[i]=g->next[i]=0;
    g->generation=g->population=0;
}
static inline void tg_rule(tg_grid *g,unsigned r) {
    g->birth=(uint16_t)(r==1?72u:r==2?4u:8u); g->survive=(uint16_t)(r==2?0u:12u);
}
static inline void tg_random(tg_grid *g,uint32_t seed) {
    tg_clear(g); if(!seed) seed=1;
    for(unsigned y=0;y<TG_N;++y) for(unsigned x=0;x<TG_N;++x) {
        seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;
        tg_set(g,x,y,(seed&3u)==0);
    }
}
static inline void tg_step(tg_grid *g) {
    unsigned pop=0;
    for(unsigned i=0;i<TG_BYTES;++i) g->next[i]=0;
    for(unsigned y=0;y<TG_N;++y) for(unsigned x=0;x<TG_N;++x) {
        unsigned n=0;
        for(int dy=-1;dy<=1;++dy) for(int dx=-1;dx<=1;++dx) {
            if(!dx&&!dy) continue;
            unsigned xx=x+(unsigned)dx, yy=y+(unsigned)dy;
            if(g->wrap) {xx&=TG_N-1u;yy&=TG_N-1u;}
            n+=tg_get(g,xx,yy);
        }
        unsigned alive=((tg_get(g,x,y)?g->survive:g->birth)>>n)&1u;
        unsigned i=y*TG_N+x;
        if(alive) {g->next[i>>3]|=(uint8_t)(1u<<(i&7u));++pop;}
    }
    for(unsigned i=0;i<TG_BYTES;++i) g->cells[i]=g->next[i];
    g->population=pop; ++g->generation;
}
#endif
