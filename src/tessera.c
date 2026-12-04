/* SPDX-License-Identifier: GPL-3.0-only */
#include "mapp.h"
#include "engine.h"
static tg_grid grid;
static void text(const mapp_api_t *a,void *s,int x,int y,const char *p) {
    while(*p){a->gfx_char(s,x,y,*p++,2);x+=8;}
}
static void hex(const mapp_api_t *a,void *s,int x,int y,uint32_t n) {
    for(int i=28;i>=0;i-=4){unsigned d=(n>>(unsigned)i)&15u;a->gfx_char(s,x,y,(char)(d<10?'0'+d:'A'+d-10),2);x+=8;}
}
static void draw(const mapp_api_t *a,void *s,unsigned cx,unsigned cy,unsigned rule,unsigned running,unsigned speed) {
    a->gfx_clear(s,0);
    text(a,s,0,0,"TESSERAGRID PICO");
    a->gfx_rect(s,0,16,130,130,3);
    for(unsigned y=0;y<TG_N;++y) for(unsigned x=0;x<TG_N;++x)
        if(tg_get(&grid,x,y)) a->gfx_fill_rect(s,1+(int)x*2,17+(int)y*2,2,2,1);
    a->gfx_rect(s,1+(int)cx*2,17+(int)cy*2,2,2,3);
    text(a,s,136,16,rule==0?"LIFE":rule==1?"HIGH":"SEEDS");
    text(a,s,136,32,grid.wrap?"WRAP":"EDGE");
    text(a,s,136,48,running?"RUN":"PAUSE");
    text(a,s,136,64,"SPD");
    a->gfx_char(s,168,64,(char)('0'+speed),2);
    text(a,s,0,148,"GEN");hex(a,s,32,148,grid.generation);
    text(a,s,0,164,"POP");hex(a,s,32,164,grid.population);
    text(a,s,0,180,"SPACE RUN N STEP");
    text(a,s,0,196,"R RAND C CLEAR M RULE");
    text(a,s,0,212,"WASD MOVE E EDIT Q EXIT");
    text(a,s,0,228,"B EDGE +/- SPEED P GLDR");
    a->gfx_present(s,64,40);
}
int32_t mapp_main(const mapp_api_t *a,int32_t argc,char **argv) {
    (void)argc;(void)argv;
    if(!a || a->version<2 || a->size<offsetof(mapp_api_t,gfx_present)+sizeof(a->gfx_present) || !a->capabilities) return -1;
    const uint32_t caps=MAPP_CAP_GFX|MAPP_CAP_KEYS|MAPP_CAP_TIMER|MAPP_CAP_YIELD|MAPP_CAP_DISPLAY;
    if((a->capabilities()&caps)!=caps || !a->gfx_create || !a->gfx_destroy || !a->gfx_clear || !a->gfx_rect || !a->gfx_fill_rect || !a->gfx_char || !a->gfx_palette || !a->gfx_present || !a->keyboard_try_read || !a->timer_millis || !a->timer_sleep || !a->yield || !a->display_clear) return -1;
    /* 192x244 = 46848 bytes, separate from the 16 KiB image arena. */
    void *s=a->gfx_create(192,244); if(!s) return -1;
    a->display_clear();
    a->gfx_palette(0,0x101820);a->gfx_palette(1,0x80D6A0);a->gfx_palette(2,0xF0E9D6);a->gfx_palette(3,0xF4B860);
    unsigned x=32,y=32,r=0,run=1,speed=4,dirty=1;
    uint32_t seed=a->timer_millis(),last=seed;
    tg_rule(&grid,r);grid.wrap=1;tg_random(&grid,seed);
    for(;;){
        int k=a->keyboard_try_read();
        if(k=='q'||k=='Q'||k==27)break;
        if(k>='A'&&k<='Z')k+=32;
        if(k>=0)dirty=1;
        switch(k){
        case ' ':run^=1;break;
        case 'n':run=0;tg_step(&grid);break;
        case 'r':tg_random(&grid,++seed);break;
        case 'c':run=0;tg_clear(&grid);break;
        case 'm':if(++r==3u)r=0;tg_rule(&grid,r);break;
        case 'b':grid.wrap^=1;break;
        case 'w':y=(y+63u)&63u;break;
        case 's':y=(y+1u)&63u;break;
        case 'a':x=(x+63u)&63u;break;
        case 'd':x=(x+1u)&63u;break;
        case 'e':case 13:run=0;tg_set(&grid,x,y,!tg_get(&grid,x,y));break;
        case '+':case '=':if(speed<8)++speed;break;
        case '-':if(speed>1)--speed;break;
        case 'p':run=0;tg_clear(&grid);tg_set(&grid,32,31,1);tg_set(&grid,33,32,1);tg_set(&grid,31,33,1);tg_set(&grid,32,33,1);tg_set(&grid,33,33,1);break;
        default:break;
        }
        uint32_t now=a->timer_millis();
        if(run && now-last >= (9u-speed)*40u){tg_step(&grid);last=now;dirty=1;}
        if(dirty){draw(a,s,x,y,r,run,speed);dirty=0;}
        a->yield();a->timer_sleep(15);
    }
    a->gfx_destroy(s);a->display_clear();return 0;
}
