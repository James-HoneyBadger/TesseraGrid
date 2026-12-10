/* SPDX-License-Identifier: MIT */
#include "../src/life.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
static Life g, other;
int main(void)
{
    unsigned i, pop;
    life_clear(&g);
    life_set(&g,-1,0,1); life_set(&g,LIFE_WIDTH,0,1);
    assert(g.population==0);
    life_set(&g,10,10,1); life_set(&g,10,10,1);
    assert(g.population==1);
    life_set(&g,10,10,0); assert(g.population==0);
    life_set(&g,10,10,1); life_set(&g,11,10,1); life_set(&g,12,10,1);
    life_step(&g);
    assert(g.population==3 && g.generation==1);
    assert(life_get(&g,11,9) && life_get(&g,11,10) && life_get(&g,11,11));
    life_step(&g);
    assert(life_get(&g,10,10) && life_get(&g,12,10));
    life_clear(&g);
    life_glider(&g,10,10);
    for(i=0;i<4;++i) life_step(&g);
    life_clear(&other); life_glider(&other,11,11);
    assert(!memcmp(g.cells,other.cells,LIFE_SIZE) && g.population==5);
    life_clear(&g); g.wrap=1;
    life_set(&g,LIFE_WIDTH-1,0,1); life_set(&g,0,0,1); life_set(&g,1,0,1);
    life_step(&g);
    assert(g.population==3 && life_get(&g,0,LIFE_HEIGHT-1));
    life_clear(&g); g.wrap=0;
    life_set(&g,LIFE_WIDTH-1,0,1); life_set(&g,0,0,1); life_set(&g,1,0,1);
    life_step(&g); assert(g.population==0);
    life_clear(&g); life_glider(&g,LIFE_WIDTH-1,LIFE_HEIGHT-1); assert(g.population==0);
    life_random(&g,123); life_random(&other,123);
    assert(!memcmp(g.cells,other.cells,LIFE_SIZE));
    for(i=0;i<100;++i) life_step(&g);
    pop=0; for(i=0;i<LIFE_SIZE;++i) pop+=g.cells[i];
    assert(g.population==pop && g.generation==100);
    puts("Windows CE portable Life engine: all checks passed");
    return 0;
}
