use super::builders::Op;
use super::bytecode::*;
use super::threads::*;

#[derive(Debug)]
struct Key {
    byte: Option<u8>,
    id: u16,
}
impl Key {
    pub fn new(byte: Option<u8>, id: u16) -> Self {
        Self { byte, id }
    }
}

#[derive(Debug)]
pub struct Parser {
    code: ByteCode,
    threads: Threads,
    keys: Vec<Key>,
    running: Vec<u16>,
}

impl Parser {
    pub fn new(ops: Vec<Op>) -> Self {
        Self {
            code: ByteCode::new(ops),
            threads: Threads::new(),
            keys: Vec::new(),
            running: vec![1],
        }
    }

    pub fn parse(&mut self, source: impl Iterator<Item = u8>) {
        let mut index: usize = 0;
        for byte in source {
            self.snip(index, Some(byte));
            index += 1;
        }
        self.snip(index, None);
    }

    fn check_keys(&mut self, byte: Option<u8>) {
        if let Some(b) = byte {
            for key in &self.keys {
                if key.byte.is_none() {
                    self.running.push(key.id);
                } else if let Some(kb) = key.byte
                    && kb == b
                {
                    self.running.push(key.id);
                } else {
                    self.threads.kill(key.id);
                }
            }
        } else {
            for key in &self.keys {
                self.running.push(key.id);
            }
        }
        self.keys.clear();
    }

    pub fn snip(&mut self, index: usize, byte: Option<u8>) {
        self.check_keys(byte);
        let mut ridx = 0;
        let mut id: u16;
        let mut ip: u16;
        while ridx < self.running.len() {
            id = unsafe { *self.running.get_unchecked(ridx) };
            ip = self.threads[id].ip;
            ridx += 1;
            let mut comm: u8;
            loop {
                comm = self.code[ip];
                match comm {
                    MATCHED => {}
                    MATCH => {
                        let val = self.code[ip + 1];
                        self.keys.push(Key::new(Some(val), id));
                        ip += 2;
                        break;
                    }
                    MATCH_ANY => {
                        self.keys.push(Key::new(None, id));
                        ip += 1;
                        break;
                    }
                    JUMP => {
                        ip = self.code.get_target_at(ip);
                    }
                    SPLIT => {
                        let target = self.code.get_target_at(ip);
                        ip += 3;
                        let (new_id, fork_id) = self.threads.fork(id, ip, target);
                        id = new_id;
                        self.running.push(fork_id);
                    }
                    STOK => {
                        ip += 1;
                    }
                    ETOK => {
                        ip += 1;
                    }
                    byte_code => panic!("Unrecognized byte code! ({})", byte_code),
                }
            }
            self.threads[id].ip = ip;
        }
        self.running.clear();
    }
}
