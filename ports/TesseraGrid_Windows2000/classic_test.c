#include "classic.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
static Grid g,h;
int main(void){
 unsigned m,b,s,i;
 reset(&g,LIFE,64,64);pattern(&g,1);step(&g);
 assert(g.pop==3&&g.cells[31*64+32]&&g.cells[33*64+32]);
 assert(parse_rule("B36/S23",&b,&s)&&b==72&&s==12);
 assert(!parse_rule("B9/S23",&b,&s));
 for(m=0;m<MODES;m++){
 reset(&g,m,64,64);randomize(&g,42,25);h=g;
 for(i=0;i<8;i++){step(&g);step(&h);}
 assert(!memcmp(&g,&h,sizeof(g)));
 assert(save_grid(&g,"classic-test.tgc"));assert(load_grid(&h,"classic-test.tgc"));assert(!memcmp(&g,&h,sizeof(g)));
 }
 reset(&g,ELEMENTARY,64,16);g.rule=90;pattern(&g,0);step(&g);assert(g.cells[64+31]==1&&g.cells[64+32]==0&&g.cells[64+33]==1);
 reset(&g,GENERATIONS,64,64);g.cells[0]=1;step(&g);assert(g.cells[0]==2);step(&g);assert(g.cells[0]==3);
 remove("classic-test.tgc");puts("Classic: all eleven modes, determinism, rules, and session round trips passed.");return 0;
}
