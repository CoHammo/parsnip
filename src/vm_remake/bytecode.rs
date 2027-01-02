use std::ops::Index;

use super::builders::Op;

pub const DONE: u8 = 0;
pub const MATCH: u8 = 1;
pub const MATCH_ANY: u8 = 2;
pub const JUMP: u8 = 3;
pub const FORK: u8 = 4;
pub const STOK: u8 = 5;
pub const ETOK: u8 = 6;

#[derive(Debug)]
pub struct ByteCode {
    code: Box<[u8]>,
}

impl ByteCode {
    pub fn new(mut ops: Vec<Op>) -> Self {
        ops.push(Op::Done);
        if ops.len() >= u16::MAX as usize {
            panic!("Too Many Ops!");
        }
        let mut code: Vec<u8> = Vec::new();
        let mut index_map: Vec<usize> = Vec::new();
        let mut jump_map: Vec<(usize, usize)> = Vec::new();
        for (index, op) in ops.into_iter().enumerate() {
            let code_idx = code.len();
            index_map.push(code_idx);
            match op {
                Op::Done => code.push(DONE),
                Op::Match(val) => code.extend([MATCH, val]),
                Op::MatchAny => code.push(MATCH_ANY),
                Op::Jump(jump) => {
                    code.push(JUMP);
                    jump_map.push((code_idx, jump.jump(index)));
                    code.extend([0, 0]);
                }
                Op::Fork(jump) => {
                    code.push(FORK);
                    jump_map.push((code_idx, jump.jump(index)));
                    code.extend([0, 0]);
                }
                Op::STok(tag) => {
                    code.push(STOK);
                    code.extend(tag.to_be_bytes());
                }
                Op::ETok(tag) => {
                    code.push(ETOK);
                    code.extend(tag.to_be_bytes());
                }
            }
        }
        for (from_code_idx, target_op_idx) in jump_map {
            let target_code_idx = index_map[target_op_idx];
            if target_code_idx > u16::MAX as usize {
                panic!("Bytecode size limit reached!");
            }
            let upper = (target_code_idx >> 8) as u8;
            let lower = target_code_idx as u8;
            code[from_code_idx + 1] = upper;
            code[from_code_idx + 2] = lower;
        }
        Self {
            code: code.into_boxed_slice(),
        }
    }

    pub fn at(&self, id: u16) -> u8 {
        unsafe { *self.code.get_unchecked(id as usize) }
    }

    pub fn get_u16(&self, idx: u16) -> u16 {
        let target = u16::from_be_bytes([self[idx + 1], self[idx + 2]]);
        target
    }
}

impl Index<u16> for ByteCode {
    type Output = u8;
    fn index(&self, idx: u16) -> &Self::Output {
        unsafe { self.code.get_unchecked(idx as usize) }
    }
}
