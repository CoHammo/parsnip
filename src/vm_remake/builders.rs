#[derive(Debug, Clone, Copy)]
pub enum Jmp {
    Up(usize),
    Back(usize),
}
impl Jmp {
    pub fn jump(&self, index: usize) -> usize {
        match self {
            Self::Up(add) => index + add,
            Self::Back(sub) => index - sub,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Op {
    Matched,
    Match(u8),
    MatchAny,
    Jump(Jmp),
    Split(Jmp),
    STok,
    ETok,
}

pub trait ToOps {
    fn ops(self) -> Vec<Op>;
}

impl ToOps for &str {
    fn ops(self) -> Vec<Op> {
        let mut ops = Vec::new();
        for byte in self.as_bytes() {
            ops.push(Op::Match(*byte));
        }
        ops
    }
}

impl ToOps for String {
    fn ops(self) -> Vec<Op> {
        let mut ops = Vec::new();
        for byte in self.into_bytes() {
            ops.push(Op::Match(byte));
        }
        ops
    }
}

pub fn str(value: impl ToOps) -> Vec<Op> {
    value.ops()
}

pub fn tok(value: impl ToOps) -> Vec<Op> {
    let mut ops = Vec::new();
    ops.push(Op::STok);
    ops.extend(value.ops());
    ops.push(Op::ETok);
    ops
}
