use std::ops::{Index, IndexMut};

#[derive(Debug)]
pub struct Thread {
    pub ip: u16,
    saves: u16,
    stack: u16,
    deps: u64,
    owner: u16,
    pub event: u32,
    prev: u16,
    pub next: u16,
}

impl Thread {
    pub fn new() -> Self {
        Self {
            ip: 0,
            saves: 0,
            stack: 0,
            deps: 0,
            owner: 0,
            event: 0,
            prev: 0,
            next: 0,
        }
    }
}

#[derive(Debug)]
pub struct Threads {
    pool: Vec<Thread>,
    pub first: u16,
    last: u16,
    free: u16,
}

impl Threads {
    pub fn new() -> Self {
        Self {
            pool: vec![Thread::new(), Thread::new()],
            first: 1,
            last: 1,
            free: 0,
        }
    }

    pub fn len(&self) -> u16 {
        self.pool.len() as u16
    }

    pub fn fork(&mut self, id: u16, fork_ip: u16) -> u16 {
        let fork_id: u16;
        if self.free == 0 {
            let len = self.pool.len();
            if len >= u16::MAX as usize {
                panic!("Thread Limit Reached!");
            }
            fork_id = len as u16;
            self.pool.push(Thread::new());
        } else {
            fork_id = self.free;
        }

        let [og, fork] = unsafe {
            self.pool
                .get_disjoint_unchecked_mut([id as usize, fork_id as usize])
        };
        fork.ip = fork_ip;
        fork.event = og.event;
        self.free = fork.next;
        fork.next = 0;
        if self.last != 0 {
            fork.prev = self.last;
            let last = self.last;
            self[last].next = fork_id;
        } else {
            fork.prev = 0;
        }
        self.last = fork_id;
        fork_id
    }

    pub fn kill(&mut self, id: u16) {
        let prev = self[id].prev;
        let next = self[id].next;
        self[id].next = self.free;
        self.free = id;

        if prev != 0 {
            self[prev].next = next;
        }
        if next != 0 {
            self[next].prev = prev;
        }
        if self.first == id {
            self.first = next;
        }
        if self.last == id {
            self.last = prev;
        }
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
