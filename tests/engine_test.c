/* SPDX-License-Identifier: GPL-3.0-only */
#include <assert.h>
#include <stdio.h>
#include "../src/engine.h"
int main(void){
    tg_grid g={0},h={0};tg_rule(&g,0);
    tg_set(&g,1,1,1);tg_set(&g,2,1,1);tg_set(&g,1,2,1);tg_set(&g,2,2,1);
    tg_step(&g);assert(g.population==4&&tg_get(&g,1,1)&&g.generation==1);
    tg_clear(&g);tg_set(&g,10,10,1);tg_set(&g,11,10,1);tg_set(&g,12,10,1);
    tg_step(&g);assert(g.population==3&&tg_get(&g,11,9)&&tg_get(&g,11,11));tg_step(&g);assert(tg_get(&g,10,10));
    tg_clear(&g);tg_set(&g,63,0,1);tg_set(&g,0,0,1);tg_set(&g,1,0,1);g.wrap=1;tg_step(&g);assert(tg_get(&g,0,63)&&tg_get(&g,0,1));
    tg_clear(&g);g.wrap=0;tg_set(&g,63,0,1);tg_set(&g,0,0,1);tg_set(&g,1,0,1);tg_step(&g);assert(g.population==0);
    tg_random(&g,123);tg_random(&h,123);assert(g.population==h.population);
    for(unsigned y=0;y<64;y++)for(unsigned x=0;x<64;x++)assert(tg_get(&g,x,y)==tg_get(&h,x,y));
    unsigned p=g.population;tg_set(&g,64,0,1);assert(g.population==p&&tg_get(&g,64,0)==0);
    tg_clear(&g);tg_rule(&g,2);tg_set(&g,10,10,1);tg_set(&g,11,10,1);tg_step(&g);assert(!tg_get(&g,10,10)&&tg_get(&g,10,9));
    tg_rule(&g,1);assert(g.birth==72&&g.survive==12);
    tg_rule(&g,0);tg_random(&g,1);for(unsigned i=0;i<200;i++){tg_step(&g);assert(g.population<=4096);}
    printf("Engine checks passed; grid bytes=%zu, generation=%u\n",sizeof g,g.generation);return 0;
}
