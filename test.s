.pos 0x100
test: .long 0xff00

.pos 0x1000
    ld $0xffffffff, r0
    ld $-5, r1
    ld 4(r2), r3
    ld (r1), r4
    ld (r4, r5, 4), r6
    st r7, 4(r0)
    st r6, (r1)
    st r0,(r0,r0,4)
    halt
    nop
fakelabel:
    mov r0, r0
    add r0, r0
    and r0, r0
    inc r0
    inca r0
    dec r0
    deca r0
    not r0
    shl $4, r0
    shr $4, r0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    j 0x0
    br fakelabel
    beq r0, fakelabel
    bgt r0, fakelabel
    j test
    gpc $10, r0
    j 8(r0)
    j *4(r0)
    j *(r0,r0,4)
    sys $2