use std::ops::{Index, IndexMut};

#[derive(Debug)]
pub struct Thread {
    pub ip: u16,
    pub event: u32,
    parent: u16,
    left: u16,
    right: u16,
}

impl Thread {
    pub fn new() -> Self {
        Self {
            ip: 0,
            event: 0,
            parent: 0,
            left: 0,
            right: 0,
        }
    }

    fn reset(&mut self) {
        unsafe {
            std::ptr::write_bytes(self as *mut Self, 0, 1);
        }
    }
}

#[derive(Debug)]
pub struct Threads {
    pool: Vec<Thread>,
    free: u16,
}

impl Threads {
    pub fn new() -> Self {
        Self {
            pool: vec![Thread::new(), Thread::new()],
            free: 0,
        }
    }

    fn alloc(&mut self) -> (u16, u16) {
        let id1: u16;
        let id2: u16;
        if self.free == 0 {
            if self.pool.len() + 1 > u16::MAX as usize {
                panic!("Thread Limit Reached!");
            }
            id1 = self.pool.len() as u16;
            id2 = id1 + 1;
            self.pool.extend([Thread::new(), Thread::new()]);
        } else {
            id1 = self.free;
            id2 = self[id1].right;
            self[id1].right = 0;
            self.free = self[id2].right;
            self[id2].right = 0;
        }
        (id1, id2)
    }

    pub fn fork(&mut self, id: u16, left_ip: u16, right_ip: u16) -> (u16, u16) {
        let (left_id, right_id) = self.alloc();
        let [og, left, right] = unsafe {
            self.pool
                .get_disjoint_unchecked_mut([id as usize, left_id as usize, right_id as usize])
        };
        og.left = left_id;
        og.right = right_id;
        left.ip = left_ip;
        left.event = og.event;
        left.parent = id;
        right.ip = right_ip;
        right.event = og.event;
        right.parent = id;
        (left_id, right_id)
    }

    pub fn kill(&mut self, id: u16) {
        let par_id = self[id].parent;
        if par_id != 0 {
            let par_first_id = self[par_id].left;
            let mut par_second_id = self[par_id].right;
            let [par, old, dead] = unsafe {
                if id == par_first_id {
                    self.pool.get_disjoint_unchecked_mut([
                        par_id as usize,
                        par_second_id as usize,
                        par_first_id as usize,
                    ])
                } else {
                    let val = self.pool.get_disjoint_unchecked_mut([
                        par_id as usize,
                        par_first_id as usize,
                        par_second_id as usize,
                    ]);
                    par_second_id = par_first_id; //variable reuse
                    val
                }
            };
            par.ip = old.ip;
            par.event = old.event;
            par.left = old.left;
            par.right = old.right;
            old.reset();
            dead.reset();
            dead.right = par_second_id;
            if self.free != 0 {
                old.right = self.free;
            }
        } else if self.free != 0 {
            self[id].right = self.free;
        }
        self.free = id;
    }
}

impl Index<u16> for Threads {
    type Output = Thread;
    fn index(&self, idx: u16) -> &Self::Output {
        unsafe { self.pool.get_unchecked(idx as usize) }
    }
}

impl IndexMut<u16> for Threads {
    fn index_mut(&mut self, idx: u16) -> &mut Self::Output {
        unsafe { self.pool.get_unchecked_mut(idx as usize) }
    }
}
