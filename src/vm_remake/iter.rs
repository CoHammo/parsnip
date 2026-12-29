#[derive(Debug)]
pub struct Snip<T> {
    pub value: Option<T>,
    pub index: u32,
}

#[derive(Debug)]
pub struct Snips<I: Iterator<Item = u8>> {
    pub index: u32,
    ended: bool,
    iter: I,
}
