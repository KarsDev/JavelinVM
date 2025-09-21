#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Opcode {
    Push(i32),
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Neq,
    Gt,
    Lt,
    Jmp(usize),
    JmpIfZero(usize),
    Syscall(u8),
    Halt,
}
