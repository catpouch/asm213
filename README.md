# asm213
A simple assembler written in Rust for the SM213 ISA, the instruction set used in CPSC 213 at UBC.

Currently, this project is untested, and does not have exact parity with the VM provided in the course. However, it does have some features the VM does not, such as more descriptive error messages, proper bytecode output, and errors for more edge cases like branch offset overflow.

I am also planning to write my own SM213 VM, and have the bones for a C compiler targeting SM213 in place.

### AI usage disclaimer
All of the code in this project was written by hand; however, Claude was consulted for assistance with a few small design decisions:
- CLI flags
- Immediate parsing (although my code ended up being quite different from Claude's idea)
- Error handling

### Contribution policy
Similarly to how I wrote the code in this project, hand-written contributions are welcome. AI-generated or otherwise vibe coded contributions are not.
