.include "gizmo.inc"
.section .text,"ax",@progbits
.global _app_start
.set W,36
.set H,22
.set S,38
.set top,$22
.set mid,$24
.set bot,$26
.set dst,$28
.macro SAY msg
 lda #<\msg
 ldx #>\msg
 jsr puts
.endm
.macro OUT ch
 lda #\ch
 jsr putc
.endm
.macro KEY ch,target
 cmp #\ch
 bne 1f
 jmp \target
1:
.endm
_app_start:
 cld
 lda #0
 sta rule
 sta wrap
 sta speed
 sta cx
 sta cy
 lda #$a7
 sta rng
 lda #$39
 sta rng+1
 jsr reset
 jsr seed_glider
 SAY cls
draw:
 SAY home
 SAY title
 SAY gen_label
 lda gen
 ldx gen+1
 jsr decimal
 SAY pop_label
 jsr population
 lda pop
 ldx pop+1
 jsr decimal
 SAY rule_label
 lda rule
 bne 1f
 SAY conway
 jmp 2f
1: SAY highlife
2: lda wrap
 bne 3f
 SAY fixed
 jmp 4f
3: SAY torus
4: lda running
 bne 5f
 SAY paused
 jmp 6f
5: SAY playing
6: SAY speed_label
 lda speed
 clc
 adc #'1'
 jsr putc
 SAY nl
 SAY controls
 SAY controls2
 lda #0
 sta row
render_row:
 ldx row
 txa
 asl a
 tax
 lda rowptrs,x
 sta mid
 lda rowptrs+1,x
 sta mid+1
 OUT '|'
 ldy #0
render_cell:
 lda (mid),y
 beq dead
 lda #'#'
 bne symbol
dead:
 lda #'.'
symbol:
 ldx running
 bne emit
 cpy cx
 bne emit
 ldx row
 cpx cy
 bne emit
 cmp #'#'
 beq 1f
 lda #'+'
 bne emit
1: lda #'@'
emit:
 jsr putc
 OUT 32
 iny
 cpy #W
 bne render_cell
 OUT '|'
 SAY nl
 inc row
 lda row
 cmp #H
 bne render_row
 SAY footer
 lda running
 bne animate
 GIZMO_CALL GIZMO_GETCHAR
 jmp key
animate:
 ldx speed
 lda delays,x
 sta delayhi
 lda #0
 sta delaylo
delay:
 lda $ffe0
 and #$40
 bne pending_key
 dec delaylo
 bne delay
 dec delayhi
 bne delay
 jsr step
 jmp draw
pending_key:
 lda $ffe2
key:
 KEY 27,quit
 KEY 3,quit
 KEY 32,toggle
 KEY 13,step_key
 KEY 43,faster
 KEY 45,slower
 ora #$20
 KEY 'q',quit
 KEY 'p',play
 KEY 'n',step_key
 KEY 'c',clear_key
 KEY 'g',glider_key
 KEY 'b',blinker_key
 KEY 'l',ship_key
 KEY 'o',pulsar_key
 KEY 'r',random_key
 KEY 't',boundary_key
 KEY 'h',rule_key
 KEY 'w',up
 KEY 's',down
 KEY 'a',left
 KEY 'd',right
 jmp draw
quit:
 SAY cls
 SAY exit_msg
 lda #0
 rts
play:
 lda running
 eor #1
 sta running
 jmp draw
step_key:
 lda #0
 sta running
 jsr step
 jmp draw
faster:
 lda speed
 cmp #2
 beq redraw
 inc speed
 jmp draw
slower:
 lda speed
 beq redraw
 dec speed
redraw:
 jmp draw
boundary_key:
 lda wrap
 eor #1
 sta wrap
 jmp draw
rule_key:
 lda rule
 eor #1
 sta rule
 jmp draw
up:
 lda cy
 beq redraw
 dec cy
 jmp draw
down:
 lda cy
 cmp #H-1
 beq redraw
 inc cy
 jmp draw
left:
 lda cx
 beq redraw
 dec cx
 jmp draw
right:
 lda cx
 cmp #W-1
 beq redraw
 inc cx
 jmp draw
toggle:
 lda #0
 sta running
 ldx cy
 txa
 asl a
 tax
 lda rowptrs,x
 sta mid
 lda rowptrs+1,x
 sta mid+1
 ldy cx
 lda (mid),y
 eor #1
 sta (mid),y
 jmp draw
clear_key:
 jsr reset
 jmp draw
glider_key:
 jsr reset
 jsr seed_glider
 jmp draw
blinker_key:
 jsr reset
 lda #1
 sta board+S*11+18
 sta board+S*11+19
 sta board+S*11+20
 jmp draw
ship_key:
 jsr reset
 ldx #0
1: lda shipptrs,x
 sta mid
 lda shipptrs+1,x
 sta mid+1
 ldy #0
 lda #1
 sta (mid),y
 inx
 inx
 cpx #9*2
 bne 1b
 jmp draw
pulsar_key:
 jsr reset
 ldx #0
1: lda pulsarptrs,x
 sta mid
 lda pulsarptrs+1,x
 sta mid+1
 ldy #0
 lda #1
 sta (mid),y
 inx
 inx
 cpx #48*2
 bne 1b
 jmp draw
random_key:
 jsr reset
 ldx #0
random_row:
 lda rowptrs,x
 sta mid
 lda rowptrs+1,x
 sta mid+1
 ldy #0
random_cell:
 lsr rng+1
 ror rng
 bcc 1f
 lda rng+1
 eor #$b4
 sta rng+1
1: lda rng
 and #3
 bne 2f
 lda #1
 bne 3f
2: lda #0
3: sta (mid),y
 iny
 cpy #W
 bne random_cell
 inx
 inx
 cpx #H*2
 bne random_row
 jmp draw
reset:
 lda #0
 sta running
 sta gen
 sta gen+1
 ldx #0
1: sta board,x
 sta board+256,x
 sta board+512,x
 sta nextboard,x
 sta nextboard+256,x
 sta nextboard+512,x
 inx
 bne 1b
 ldx #0
2: sta board+768,x
 sta nextboard+768,x
 inx
 cpx #144
 bne 2b
 rts
seed_glider:
 lda #1
 sta board+S*2+3
 sta board+S*3+4
 sta board+S*4+2
 sta board+S*4+3
 sta board+S*4+4
 rts
; Reconstruct halo on each generation, including toroidal corners.
halo:
 ldx #0
halo_row:
 lda midptrs,x
 sta mid
 lda midptrs+1,x
 sta mid+1
 lda wrap
 beq 1f
 ldy #W
 lda (mid),y
 jmp 2f
1: lda #0
2: ldy #0
 sta (mid),y
 lda wrap
 beq 3f
 ldy #1
 lda (mid),y
 jmp 4f
3: lda #0
4: ldy #W+1
 sta (mid),y
 inx
 inx
 cpx #H*2
 bne halo_row
 ldx #0
halo_ends:
 lda wrap
 beq 1f
 lda board+S*H,x
 jmp 2f
1: lda #0
2: sta board,x
 lda wrap
 beq 3f
 lda board+S,x
 jmp 4f
3: lda #0
4: sta board+S*(H+1),x
 inx
 cpx #S
 bne halo_ends
 rts
step:
 jsr halo
 ldx #0
 stx row
step_row:
 ldx row
 txa
 asl a
 tax
 lda topptrs,x
 sta top
 lda topptrs+1,x
 sta top+1
 lda midptrs,x
 sta mid
 lda midptrs+1,x
 sta mid+1
 lda botptrs,x
 sta bot
 lda botptrs+1,x
 sta bot+1
 lda dstptrs,x
 sta dst
 lda dstptrs+1,x
 sta dst+1
 ldy #1
step_cell:
 dey
 clc
 lda (top),y
 adc (mid),y
 adc (bot),y
 iny
 adc (top),y
 adc (bot),y
 iny
 adc (top),y
 adc (mid),y
 adc (bot),y
 dey
 cmp #3
 beq born
 cmp #2
 beq survive
 cmp #6
 bne dies
 lda rule
 beq dies
 lda (mid),y
 bne dies
born:
 lda #1
 bne store
survive:
 lda (mid),y
 jmp store
dies:
 lda #0
store:
 sta (dst),y
 iny
 cpy #W+1
 bne step_cell
 inc row
 lda row
 cmp #H
 bne step_row
 ldx #0
copy_pages:
 lda nextboard,x
 sta board,x
 lda nextboard+256,x
 sta board+256,x
 lda nextboard+512,x
 sta board+512,x
 inx
 bne copy_pages
 ldx #0
copy_tail:
 lda nextboard+768,x
 sta board+768,x
 inx
 cpx #144
 bne copy_tail
 inc gen
 bne 1f
 inc gen+1
1: rts
population:
 lda #0
 sta pop
 sta pop+1
 ldx #0
pop_row:
 lda rowptrs,x
 sta mid
 lda rowptrs+1,x
 sta mid+1
 ldy #0
pop_cell:
 lda (mid),y
 beq 1f
 inc pop
 bne 1f
 inc pop+1
1: iny
 cpy #W
 bne pop_cell
 inx
 inx
 cpx #H*2
 bne pop_row
 rts
; Fixed width decimal 00000..65535, generation wraps at 65536.
decimal:
 sta number
 stx number+1
 ldx #0
decimal_digit:
 lda #'0'
 sta digit
subtract:
 lda number+1
 cmp divhi,x
 bcc digit_done
 bne can_subtract
 lda number
 cmp divlo,x
 bcc digit_done
can_subtract:
 sec
 lda number
 sbc divlo,x
 sta number
 lda number+1
 sbc divhi,x
 sta number+1
 inc digit
 jmp subtract
digit_done:
 lda digit
 jsr putc
 inx
 cpx #5
 bne decimal_digit
 rts
putc:
 pha
1: lda $ffe0
 bpl 1b
 pla
 sta $ffe1
 rts
puts:
 sta $20
 stx $21
 ldy #0
1: lda ($20),y
 beq 2f
 jsr putc
 iny
 bne 1b
2: rts
cls: .byte 27
 .asciz "[2J"
home: .byte 27
 .asciz "[H"
title: .asciz "TesseraGrid 0.2 | GizmoOS | 36 x 22 Life\r\n"
gen_label: .asciz "Generation "
pop_label: .asciz "  Population "
rule_label: .asciz "  "
conway: .asciz "B3/S23 "
highlife: .asciz "B36/S23"
fixed: .asciz "  Fixed "
torus: .asciz "  Wrap  "
paused: .asciz " Pause"
playing: .asciz " Run  "
speed_label: .asciz "  Speed "
nl: .asciz "\r\n"
controls: .asciz "WASD move | SPACE edit | P run/pause | N step | +/- speed | Q quit\r\n"
controls2: .asciz "C clear | G glider | B blinker | L ship | O pulsar | R random | T wrap | H rule\r\n"
footer: .asciz "+ dead cursor, @ live cursor, # live, . dead. RAM only.                 \r\n"
exit_msg: .asciz "TesseraGrid closed.\r\n"
delays: .byte 255,64,4
divlo: .byte <10000,<1000,<100,<10,<1
divhi: .byte >10000,>1000,>100,>10,>1
gen: .word 0
pop: .word 0
number: .word 0
digit: .byte 0
row: .byte 0
cx: .byte 0
cy: .byte 0
rule: .byte 0
wrap: .byte 0
running: .byte 0
speed: .byte 0
delaylo: .byte 0
delayhi: .byte 0
rng: .word 0
rowptrs: .word board+39,board+77,board+115,board+153,board+191,board+229,board+267,board+305,board+343,board+381,board+419,board+457,board+495,board+533,board+571,board+609,board+647,board+685,board+723,board+761,board+799,board+837
topptrs: .word board+0,board+38,board+76,board+114,board+152,board+190,board+228,board+266,board+304,board+342,board+380,board+418,board+456,board+494,board+532,board+570,board+608,board+646,board+684,board+722,board+760,board+798
midptrs: .word board+38,board+76,board+114,board+152,board+190,board+228,board+266,board+304,board+342,board+380,board+418,board+456,board+494,board+532,board+570,board+608,board+646,board+684,board+722,board+760,board+798,board+836
botptrs: .word board+76,board+114,board+152,board+190,board+228,board+266,board+304,board+342,board+380,board+418,board+456,board+494,board+532,board+570,board+608,board+646,board+684,board+722,board+760,board+798,board+836,board+874
dstptrs: .word nextboard+38,nextboard+76,nextboard+114,nextboard+152,nextboard+190,nextboard+228,nextboard+266,nextboard+304,nextboard+342,nextboard+380,nextboard+418,nextboard+456,nextboard+494,nextboard+532,nextboard+570,nextboard+608,nextboard+646,nextboard+684,nextboard+722,nextboard+760,nextboard+798,nextboard+836
shipptrs: .word board+395,board+398,board+437,board+471,board+475,board+510,board+511,board+512,board+513
pulsarptrs: .word board+204,board+394,board+470,board+660,board+205,board+395,board+471,board+661,board+206,board+396,board+472,board+662,board+210,board+400,board+476,board+666,board+211,board+401,board+477,board+667,board+212,board+402,board+478,board+668,board+278,board+316,board+354,board+506,board+544,board+582,board+283,board+321,board+359,board+511,board+549,board+587,board+285,board+323,board+361,board+513,board+551,board+589,board+290,board+328,board+366,board+518,board+556,board+594
board: .space 912,0
nextboard: .space 912,0
