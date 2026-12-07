.include "gizmo.inc"
.section .text,"ax",@progbits
.global _app_start
.set W,36
.set H,22
.set S,38
.set E_CPU,0
.set E_VGA,1
.set PSTRIDE,5
.set top,$22
.set mid,$24
.set bot,$26
.set dst,$28
.set shadowptr,$2a
.set pp,$2c
.set qq,$2e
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
 tsx
 stx entry_sp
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
 ; Initialize independent display and dirty-cell shadow.
 lda #1
 ldx #0
1: sta shadow,x
 sta shadow+256,x
 sta shadow+512,x
 inx
 bne 1b
 ldx #0
2: sta shadow+768,x
 inx
 cpx #144
 bne 2b
 lda #0
 sta jobidx
 sta engine
 sta accel_ok
 jsr static_jobs
 jsr probe_accel
draw:
 lda #0
 sta row
 lda #32
 sta ypos
render_row:
 ldx row
 txa
 asl a
 tax
 lda rowptrs,x
 sta mid
 lda rowptrs+1,x
 sta mid+1
 lda shadowptrs,x
 sta shadowptr
 lda shadowptrs+1,x
 sta shadowptr+1
 lda #16
 sta xpos
 lda #0
 sta xpos+1
 sta col
render_cell:
 ldy col
 lda (mid),y
 beq dead
 lda #10
 bne symbol
dead:
 lda #1
symbol:
 ldx running
 bne compare
 cpy cx
 bne compare
 ldx row
 cpx cy
 bne compare
 cmp #10
 beq 1f
 lda #14
 bne compare
1: lda #15
compare:
 cmp (shadowptr),y
 beq unchanged
 sta (shadowptr),y
 sta cellcolor
 jsr cell_rect
unchanged:
 clc
 lda xpos
 adc #8
 sta xpos
 bcc 1f
 inc xpos+1
1: inc col
 lda col
 cmp #W
 bne render_cell
 clc
 lda ypos
 adc #8
 sta ypos
 inc row
 lda row
 cmp #H
 beq 1f
 jmp render_row
1: jsr status_line
 lda #GIZMO_GFX_PRESENT
 sta op
 jsr req
 sta $ffe4
 lda #0
 sta $ffe4
 jsr transact
 bcc 1f
 jmp graphics_failed
1: lda running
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
 KEY 91,rotate_ccw
 KEY 93,rotate_cw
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
 KEY 'v',engine_key
 KEY 'u',undo_key
 KEY 'x',flip_key
 KEY 'k',beacon_key
 KEY 'm',acorn_key
 KEY 'y',pent_key
 KEY 'w',up
 KEY 's',down
 KEY 'a',left
 KEY 'd',right
 jmp draw
quit:
 lda #GIZMO_GFX_MODE
 sta op
 jsr req
 sta $ffe4
 lda #1
 sta $ffe4
 lda #0
 sta $ffe4
 jsr transact
 bcc 1f
 jmp graphics_failed
1: SAY cls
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
 jsr snapshot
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
 jsr snapshot
 jsr reset
 jmp draw
glider_key:
 jsr snapshot
 jsr reset
 jsr seed_glider
 jmp draw
blinker_key:
 jsr snapshot
 jsr reset
 lda #1
 sta board+S*11+18
 sta board+S*11+19
 sta board+S*11+20
 jmp draw
ship_key:
 jsr snapshot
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
 jsr snapshot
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
; Beacon: two 2x2 blocks on a diagonal, an oscillator with a transient, so a
; single generation visibly changes.
beacon_key:
 jsr snapshot
 jsr reset
 lda #1
 sta board+S*10+15
 sta board+S*10+16
 sta board+S*11+15
 sta board+S*11+16
 sta board+S*12+17
 sta board+S*12+18
 sta board+S*13+17
 sta board+S*13+18
 jmp draw

; Acorn: a seven-cell seed with a long, chaotic life.
acorn_key:
 jsr snapshot
 jsr reset
 lda #1
 sta board+S*13+15
 sta board+S*14+18
 sta board+S*15+14
 sta board+S*15+15
 sta board+S*15+18
 sta board+S*15+19
 sta board+S*15+20
 jmp draw

; Pentadecathlon: period 15, the longest-period small oscillator.
pent_key:
 jsr snapshot
 jsr reset
 lda #1
 sta board+S*10+15
 sta board+S*10+20
 sta board+S*11+13
 sta board+S*11+14
 sta board+S*11+16
 sta board+S*11+17
 sta board+S*11+18
 sta board+S*11+19
 sta board+S*11+21
 sta board+S*11+22
 sta board+S*12+15
 sta board+S*12+20
 jmp draw

random_key:
 jsr snapshot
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
 jsr snapshot
 lda engine
 beq step_cpu
 jsr step_vga
 rts
step_cpu:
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
board_commit:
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
 ldy statuspos
 sta statustext,y
 inc statuspos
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
exit_msg: .asciz "TesseraGrid graphics closed.\r\n"
errmsg: .asciz "Graphics unavailable or command failed. Use TESSERA2.BIN.\r\n"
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
shadowptrs: .word shadow+39,shadow+77,shadow+115,shadow+153,shadow+191,shadow+229,shadow+267,shadow+305,shadow+343,shadow+381,shadow+419,shadow+457,shadow+495,shadow+533,shadow+571,shadow+609,shadow+647,shadow+685,shadow+723,shadow+761,shadow+799,shadow+837
shadow: .space 912,0
board: .space 912,0
nextboard: .space 912,0

; ---- Optional VGA core 1 Life acceleration -------------------------------
; The worker keeps an independent 64 KiB arena. A generation is uploaded as
; two 55-byte writes, computed by CP_LIFESTEP and fetched back as four
; 32-byte reads. The population the worker reports must match the population
; this CPU counts while unpacking, otherwise the whole generation is thrown
; away and the authoritative CPU engine runs instead.
probe_accel:
 lda #GIZMO_CP_LIFE_CAPS
 sta op
 jsr req
 sta $ffe4
 lda #0
 sta $ffe4
 jsr transact
 bcs 9f
 lda $ffe4
 cmp #1
 bne 9f
 lda #1
 sta accel_ok
9: rts

engine_key:
 lda accel_ok
 beq 9f
 lda engine
 eor #1
 sta engine
9: jmp draw

step_vga:
 jsr pack_board
 jsr upload_board
 bcs vfail
 jsr life_job
 bcs vfail
 jsr download_board
 bcs vfail
 jsr unpack_board
 lda poplo
 cmp wpop
 bne vfail
 lda pophi
 cmp wpop+1
 bne vfail
 jsr board_commit
 rts
vfail:
 lda #0
 sta accel_ok
 sta engine
 jsr step_cpu
 rts

; Board rows 1..22, columns 1..36, to five packed bytes per row.
pack_board:
 lda #0
 ldx #0
1: sta packbuf,x
 inx
 cpx #112
 bne 1b
 lda #0
 sta rowidx
2: ldy rowidx
 tya
 asl a
 tax
 lda rowptrs,x
 sta pp
 lda rowptrs+1,x
 sta pp+1
 lda rowidx
 asl a
 asl a
 clc
 adc rowidx
 clc
 adc #<packbuf
 sta qq
 lda #>packbuf
 adc #0
 sta qq+1
 lda #0
 sta xcell
3: ldy xcell
 lda (pp),y
 beq 5f
 lda xcell
 lsr a
 lsr a
 lsr a
 tay
 lda xcell
 and #7
 tax
 lda bitmask,x
 ora (qq),y
 sta (qq),y
5: inc xcell
 lda xcell
 cmp #W
 bne 3b
 inc rowidx
 lda rowidx
 cmp #H
 bne 2b
 rts

; Packed rows to the next-generation board, counting the population.
unpack_board:
 lda #0
 sta poplo
 sta pophi
 sta rowidx
1: lda rowidx
 asl a
 asl a
 clc
 adc rowidx
 clc
 adc #<packbuf
 sta qq
 lda #>packbuf
 adc #0
 sta qq+1
 ldy rowidx
 tya
 asl a
 tax
 lda dstptrs,x
 sta pp
 lda dstptrs+1,x
 sta pp+1
 lda #0
 sta xcell
2: lda xcell
 lsr a
 lsr a
 lsr a
 tay
 lda (qq),y
 sta tmpb
 lda xcell
 and #7
 tax
 lda tmpb
 and bitmask,x
 beq 4f
 lda #1
 ldy xcell
 iny
 sta (pp),y
 inc poplo
 bne 5f
 inc pophi
 bne 5f
4: lda #0
 ldy xcell
 iny
 sta (pp),y
5: inc xcell
 lda xcell
 cmp #W
 bne 2b
 inc rowidx
 lda rowidx
 cmp #H
 bne 1b
 rts

upload_board:
 lda #<packbuf
 sta pp
 lda #>packbuf
 sta pp+1
 lda #0
 sta wrtoff
 sta wrtoff+1
 jsr ram_write
 bcs 9f
 lda #<(packbuf+55)
 sta pp
 lda #>(packbuf+55)
 sta pp+1
 lda #55
 sta wrtoff
 lda #0
 sta wrtoff+1
 jsr ram_write
9: rts

; Send the 55 bytes at (pp) to arena offset wrtoff.
ram_write:
 lda #GIZMO_CP_RAM_WRITE
 sta op
 jsr req
 sta $ffe4
 lda #57
 sta $ffe4
 lda wrtoff
 sta $ffe4
 lda wrtoff+1
 sta $ffe4
 ldy #0
1: lda (pp),y
 sta $ffe4
 iny
 cpy #55
 bne 1b
 jsr transact
 rts

download_board:
 lda #<packbuf
 sta pp
 lda #>packbuf
 sta pp+1
 lda #128
 sta wrtoff
 lda #0
 sta wrtoff+1
 lda #32
 sta rdlen
 jsr ram_read
 bcs 9f
 lda #<(packbuf+32)
 sta pp
 lda #>(packbuf+32)
 sta pp+1
 lda #160
 sta wrtoff
 lda #0
 sta wrtoff+1
 lda #32
 sta rdlen
 jsr ram_read
 bcs 9f
 lda #<(packbuf+64)
 sta pp
 lda #>(packbuf+64)
 sta pp+1
 lda #192
 sta wrtoff
 lda #0
 sta wrtoff+1
 lda #32
 sta rdlen
 jsr ram_read
 bcs 9f
 lda #<(packbuf+96)
 sta pp
 lda #>(packbuf+96)
 sta pp+1
 lda #224
 sta wrtoff
 lda #0
 sta wrtoff+1
 lda #14
 sta rdlen
 jsr ram_read
9: rts

; Read rdlen bytes from arena offset wrtoff into (pp).
ram_read:
 lda #GIZMO_CP_RAM_READ
 sta op
 jsr req
 sta $ffe4
 lda #3
 sta $ffe4
 lda wrtoff
 sta $ffe4
 lda wrtoff+1
 sta $ffe4
 lda rdlen
 sta $ffe4
 jsr transact
 bcs 9f
 ldy #0
1: lda $ffe4
 sta (pp),y
 iny
 cpy rdlen
 bne 1b
 clc
 rts
9: sec
 rts

; Submit one generation and keep the population the worker reports.
life_job:
 lda #0
 sta lifeargs+3
 lda wrap
 beq 1f
 lda #1
 sta lifeargs+3
1: lda rule
 sta lifeargs+4
 lda #GIZMO_CP_LIFESTEP
 sta op
 jsr req
 sta $ffe4
 lda #11
 sta $ffe4
 ldx #0
2: lda lifeargs,x
 sta $ffe4
 inx
 cpx #11
 bne 2b
 jsr transact
 bcs 9f
 lda $ffe4
 sta wpop
 lda $ffe4
 sta wpop+1
 lda $ffe4
 lda $ffe4
 lda $ffe4
 lda $ffe4
 lda $ffe4
 lda $ffe4
 clc
 rts
9: sec
 rts

lifeargs: .byte 1,W,H,0,0,0,0,128,0,PSTRIDE,0
bitmask: .byte 1,2,4,8,16,32,64,128
packbuf: .space 112,0
engine: .byte 0
accel_ok: .byte 0
rowidx: .byte 0
xcell: .byte 0
wrtoff: .word 0
rdlen: .byte 0
tmpb: .byte 0
wpop: .word 0
poplo: .byte 0
pophi: .byte 0
undogen: .word 0
undopop: .word 0
wi: .byte 0
wj: .byte 0
xmode: .byte 0
cellv: .byte 0
colbase: .byte 0
tmpa: .byte 0
; 13*row, used to index the 13x13 transform window.
mul13: .byte 0,13,26,39,52,65,78,91,104,117,130,143,156
rbuf: .space 169,0
undoboard: .space 912,0

; ---- Undo and pattern transforms ----------------------------------------
; Every board mutation snapshots the board, generation and population first,
; so U restores exactly what was on screen before the last edit or step. The
; shadow is invalidated so the whole board redraws, including cells that go
; back to their earlier colour.
snapshot:
 ldx #0
1: lda board,x
 sta undoboard,x
 lda board+256,x
 sta undoboard+256,x
 lda board+512,x
 sta undoboard+512,x
 inx
 bne 1b
 ldx #0
2: lda board+768,x
 sta undoboard+768,x
 inx
 cpx #144
 bne 2b
 lda gen
 sta undogen
 lda gen+1
 sta undogen+1
 lda pop
 sta undopop
 lda pop+1
 sta undopop+1
 rts

undo_key:
 lda #0
 sta running
 ldx #0
1: lda undoboard,x
 sta board,x
 lda undoboard+256,x
 sta board+256,x
 lda undoboard+512,x
 sta board+512,x
 inx
 bne 1b
 ldx #0
2: lda undoboard+768,x
 sta board+768,x
 inx
 cpx #144
 bne 2b
 lda undogen
 sta gen
 lda undogen+1
 sta gen+1
 lda undopop
 sta pop
 lda undopop+1
 sta pop+1
 jsr dirty_all
 jmp draw

; Make every cell redraw by giving the shadow a value no cell state uses.
dirty_all:
 lda #$ff
 ldx #0
1: sta shadow,x
 sta shadow+256,x
 sta shadow+512,x
 inx
 bne 1b
 ldx #0
2: sta shadow+768,x
 inx
 cpx #144
 bne 2b
 rts

; Transforms act on the 13x13 window centred on the cursor, the size of the
; largest built-in pattern. The window must fit on the board; near an edge
; the operation is ignored rather than clipped.
.set RS,13
window_ok:
 lda cx
 cmp #6
 bcc 9f
 cmp #W-6
 bcs 9f
 lda cy
 cmp #6
 bcc 9f
 cmp #H-6
 bcs 9f
 clc
 rts
9: sec
 rts

rotate_cw:
 lda #0
 sta xmode
 jmp transform
rotate_ccw:
 lda #1
 sta xmode
 jmp transform
flip_key:
 lda #2
 sta xmode
transform:
 jsr window_ok
 bcs 9f
 lda cx
 sec
 sbc #6
 sta colbase
 jsr snapshot
 jsr load_window
 jsr store_window
 jsr dirty_all
9: jmp draw

; Copy the window into rbuf so a transform never reads a cell it already
; overwrote.
load_window:
 lda #0
 sta wi
1: lda wi
 clc
 adc cy
 sec
 sbc #6
 asl a
 tax
 lda rowptrs,x
 sta pp
 lda rowptrs+1,x
 sta pp+1
 clc
 lda pp
 adc colbase
 sta pp
 lda pp+1
 adc #0
 sta pp+1
 ldx wi
 lda mul13,x
 clc
 adc #<rbuf
 sta qq
 lda #>rbuf
 adc #0
 sta qq+1
 ldy #0
2: lda (pp),y
 sta (qq),y
 iny
 cpy #RS
 bne 2b
 inc wi
 lda wi
 cmp #RS
 bne 1b
 rts

; Write the transformed window back. xmode picks clockwise, counter-clockwise
; or a horizontal mirror; the source index is derived in rbuf coordinates.
store_window:
 lda #0
 sta wi
sw_row:
 lda #0
 sta wj
sw_col:
 lda xmode
 cmp #2
 beq sw_flip
 cmp #1
 beq sw_ccw
 lda #RS-1
 sec
 sbc wj
 sta tmpa          ; clockwise: source row 12-wj
 lda wi
 sta tmpb          ;            source col wi
 jmp sw_index
sw_ccw:
 lda wj
 sta tmpa          ; counter-clockwise: source row wj
 lda #RS-1
 sec
 sbc wi
 sta tmpb          ;                    source col 12-wi
 jmp sw_index
sw_flip:
 lda wi
 sta tmpa          ; mirror: source row wi
 lda #RS-1
 sec
 sbc wj
 sta tmpb          ;         source col 12-wj
sw_index:
 ldx tmpa
 lda mul13,x
 clc
 adc tmpb
 tay
 lda #<rbuf
 sta qq
 lda #>rbuf
 sta qq+1
 lda (qq),y
 sta cellv
 lda wi
 clc
 adc cy
 sec
 sbc #6
 asl a
 tax
 lda rowptrs,x
 sta pp
 lda rowptrs+1,x
 sta pp+1
 clc
 lda pp
 adc colbase
 sta pp
 lda pp+1
 adc #0
 sta pp+1
 ldy wj
 lda cellv
 sta (pp),y
 inc wj
 lda wj
 cmp #RS
 beq 1f
 jmp sw_col
1: inc wi
 lda wi
 cmp #RS
 beq 2f
 jmp sw_row
2: rts

; Static graphics and acknowledged dirty-rectangle rendering.
; The mode uses 36x22 cells on an 8-pixel pitch. A full redraw occurs only
; when cells change, with a single PRESENT after the complete frame.
static_jobs:
 ldy jobidx
 lda jobs,y
 cmp #$ff
 bne 1f
 rts
1: sta op
 jsr req
 sta $ffe4
 iny
 lda jobs,y
 sta count
 sta $ffe4
 iny
2: lda count
 beq 3f
 lda jobs,y
 sta $ffe4
 iny
 dec count
 jmp 2b
3: sty jobidx
 jsr transact
 bcs 4f
 jmp static_jobs
4: jmp graphics_failed

cell_rect:
 lda #GIZMO_GFX_RECT
 sta op
 jsr req
 sta $ffe4
 lda #9
 sta $ffe4
 lda xpos
 sta $ffe4
 lda xpos+1
 sta $ffe4
 lda ypos
 sta $ffe4
 lda #0
 sta $ffe4
 lda #7
 sta $ffe4
 lda #0
 sta $ffe4
 lda #7
 sta $ffe4
 lda #0
 sta $ffe4
 lda cellcolor
 sta $ffe4
 jsr transact
 bcc 1f
 jmp graphics_failed
1: rts

status_line:
 ; Compose fixed-width status in RAM, not on the console.
 lda #4
 sta statuspos
 lda gen
 ldx gen+1
 jsr decimal
 jsr population
 lda #14
 sta statuspos
 lda pop
 ldx pop+1
 jsr decimal
 lda rule
 beq 1f
 lda #'6'
 bne 2f
1: lda #' '
2: sta statustext+22
 lda wrap
 beq 3f
 lda #'W'
 bne 4f
3: lda #'F'
4: sta statustext+30
 lda engine
 beq 20f
 lda #'V'
 bne 21f
20: lda #'C'
21: sta statustext+29
 lda running
 beq 5f
 lda #'R'
 bne 6f
5: lda #'P'
6: sta statustext+32
 lda speed
 clc
 adc #'1'
 sta statustext+34
 ; Clear only status line, preserving the board and help.
 lda #GIZMO_GFX_RECT
 sta op
 jsr req
 sta $ffe4
 lda #9
 sta $ffe4
 ldx #0
7: lda statusrect,x
 sta $ffe4
 inx
 cpx #9
 bne 7b
 jsr transact
 bcc 8f
 jmp graphics_failed
8: lda #GIZMO_GFX_TEXT
 sta op
 jsr req
 sta $ffe4
 lda #41
 sta $ffe4
 ldx #0
9: lda statusargs,x
 sta $ffe4
 inx
 cpx #41
 bne 9b
 jsr transact
 bcc 10f
 jmp graphics_failed
10: rts

graphics_failed:
 ; Unwind any nested drawing call; shell console restores text mode.
 ldx entry_sp
 txs
 SAY errmsg
 lda #0
 rts
transact:
    lda #GIZMO_CP_SUBMIT
    jsr cmd
    bne bad
    jsr resp
    lda $ffe4
    cmp #2
    bne bad
    lda $ffe4
    sta idlo
    lda $ffe4
    sta idhi
    lda #0
    sta ticks
    lda #$ff
    sta ticks+1
poll:
    lda #GIZMO_CP_FETCH
    jsr cmd
    beq ack
    cmp #GIZMO_CP_WAIT
    bne bad
    dec ticks
    bne poll
    dec ticks+1
    bne poll
bad:
    sec
    rts
ack:
    jsr resp
    lda $ffe4
    cmp #4
    bcc bad
    lda $ffe4
    cmp idlo
    bne bad
    lda $ffe4
    cmp idhi
    bne bad
    lda $ffe4
    cmp op
    bne bad
    lda $ffe4
    bne bad
    clc
    rts
cmd:
    sta $ffe3
1:  lda $ffe3
    bmi 1b
    rts
req:
    pha
    lda #1
    sta $ffe5
    lda #0
    sta $ffe6
    lda #$f0
    sta $ffe7
    pla
    rts
resp:
    lda #1
    sta $ffe5
    lda #0
    sta $ffe6
    lda #$f1
    sta $ffe7
    rts

entry_sp: .byte 0
jobidx: .byte 0
op: .byte 0
count: .byte 0
idlo: .byte 0
idhi: .byte 0
ticks: .word 0
xpos: .word 0
ypos: .byte 0
col: .byte 0
cellcolor: .byte 0
statuspos: .byte 0
statusrect: .byte 8,0,18,0,48,1,8,0,0
statusargs: .byte 8,0,18,0,1,15
statustext: .ascii "Gen 00000 Pop 00000 B3 /S23   F P 1"
jobs:
 .byte 64,0,65,1,1,66,1,0,68,9,16,0,32,0,32,1,176,0
 .byte 1,73,31,8,0,5,0,1,14,84,101,115,115,101,114,97,71,114
 .byte 105,100,32,48,46,52,32,124,32,71,105,122,109,111,79,83,73,40
 .byte 8,0,210,0,1,15,87,65,83,68,32,109,111,118,101,32,83,80
 .byte 65,67,69,32,101,100,105,116,32,80,32,112,108,97,121,32,78,32
 .byte 115,116,101,112,73,39,8,0,221,0,1,15,71,32,66,32,76,32
 .byte 79,32,75,32,77,32,89,32,112,97,116,116,32,84,32,72,32,43
 .byte 32,45,32,81,32,113,117,105,116,73,41,8,0,232,0,1,11,85
 .byte 32,117,110,100,111,32,91,32,93,32,114,111,116,97,116,101,32,88
 .byte 32,109,105,114,114,111,114,32,86,32,101,110,103,105,110,101,255
