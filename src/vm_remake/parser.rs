use super::builders::Op;
use super::bytecode::*;
use super::events::*;
use super::threads::*;

#[derive(Debug)]
pub struct Parser {
    code: ByteCode,
    threads: Threads,
    events: Events,
    best: Option<u32>,
}

impl Parser {
    pub fn new(ops: Vec<Op>) -> Self {
        Self {
            code: ByteCode::new(ops),
            threads: Threads::new(),
            events: Events::new(),
            best: None,
        }
    }

    pub fn parse(&mut self, source: impl Iterator<Item = u8>) -> (bool, Option<Vec<Token>>) {
        let mut index: usize = 0;
        for byte in source {
            self.snip(index, Some(byte));
            index += 1;
        }
        self.snip(index, None);
        if let Some(event) = self.best {
            if event != 0 {
                (true, Some(self.events.build(event)))
            } else {
                (true, None)
            }
        } else {
            (false, None)
        }
    }

    pub fn snip(&mut self, index: usize, byte: Option<u8>) {
        let mut id: u16 = self.threads.first;
        let mut ip: u16;
        while id != 0 {
            ip = self.threads[id].ip;
            let mut comm: u8;
            loop {
                comm = self.code[ip];
                match comm {
                    DONE => {
                        self.best = Some(self.threads[id].event);
                        break;
                    }
                    MATCH => {
                        if let Some(b) = byte {
                            if self.code[ip + 1] != b {
                                self.threads.kill(id);
                            } else {
                                self.threads[id].ip = ip + 2;
                            }
                        } else {
                            self.threads.kill(id);
                        }
                        break;
                    }
                    MATCH_ANY => {
                        self.threads[id].ip = ip + 1;
                        break;
                    }
                    JUMP => {
                        ip = self.code.get_u16(ip);
                    }
                    FORK => {
                        let target = self.code.get_u16(ip);
                        ip += 3;
                        self.threads.fork(id, target);
                    }
                    STOK => {
                        ip += 1;
                        let tag = self.code.get_u16(ip);
                        self.threads[id].event =
                            self.events.push(true, index, tag, self.threads[id].event);
                    }
                    ETOK => {
                        let tag = self.code.get_u16(ip);
                        self.threads[id].event =
                            self.events.push(false, index, tag, self.threads[id].event);
                        ip += 1;
                    }
                    byte_code => panic!("Unrecognized byte code! ({})", byte_code),
                }
            }
            id = self.threads[id].next;
        }
    }
}
