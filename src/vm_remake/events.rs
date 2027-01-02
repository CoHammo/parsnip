use std::ops::{Index, IndexMut};

#[derive(Debug)]
pub struct Event {
    pub start: bool,
    pub index: usize,
    pub tag: u16,
    prev: u32,
}

#[derive(Debug)]
pub struct Token {
    pub start: bool,
    pub index: usize,
    pub tag: u16,
}

#[derive(Debug)]
pub struct Events {
    events: Vec<Event>,
}

impl Events {
    pub fn new() -> Self {
        Self {
            events: vec![Event {
                start: false,
                index: 0,
                tag: 0,
                prev: 0,
            }],
        }
    }

    pub fn push(&mut self, start: bool, index: usize, tag: u16, prev: u32) -> u32 {
        let id = self.events.len();
        if id == u32::MAX as usize {
            panic!("Event Limit Reached!");
        }
        self.events.push(Event {
            start,
            index,
            tag,
            prev,
        });
        id as u32
    }

    pub fn build(&self, mut id: u32) -> Vec<Token> {
        let mut tokens = Vec::new();
        while id != 0 {
            let event = unsafe { self.events.get_unchecked(id as usize) };
            tokens.push(Token {
                start: event.start,
                index: event.index,
                tag: event.tag,
            });
            id = event.prev;
        }
        tokens
    }
}
