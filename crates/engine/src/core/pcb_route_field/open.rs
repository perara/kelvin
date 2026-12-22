use std::cmp::Reverse;
use std::collections::BinaryHeap;

const SPAN: u32 = 6;
const BIAS: i32 = 1 << 27;
const AXIS: u32 = 28;
const MASK: u64 = (1 << AXIS) - 1;

#[derive(Default)]
pub(super) struct Open {
    near: BinaryHeap<Reverse<u128>>,
    far: Vec<Vec<Reverse<u128>>>,
    at: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Entry {
    pub(super) priority: u32,
    pub(super) estimate: u32,
    pub(super) layer: u8,
    pub(super) x: i32,
    pub(super) y: i32,
}

pub(super) fn pack_spot((layer, x, y): (u8, i32, i32)) -> u64 {
    (u64::from(layer) << (2 * AXIS)) | (((x + BIAS) as u64) << AXIS) | (y + BIAS) as u64
}

pub(super) fn unpack_spot(key: u64) -> (u8, i32, i32) {
    let axis = |value: u64| (value & MASK) as i32 - BIAS;
    ((key >> (2 * AXIS)) as u8, axis(key >> AXIS), axis(key))
}

impl Entry {
    fn pack(self) -> u128 {
        (u128::from(self.priority) << 96) | (u128::from(self.estimate) << 64) | u128::from(pack_spot((self.layer, self.x, self.y)))
    }

    fn unpack(key: u128) -> Entry {
        let (layer, x, y) = unpack_spot(key as u64);
        Entry { priority: (key >> 96) as u32, estimate: (key >> 64) as u32, layer, x, y }
    }
}

impl Open {
    pub(super) fn clear(&mut self) {
        self.near.clear();
        self.far.clear();
        self.at = 0;
    }

    pub(super) fn push(&mut self, entry: Entry) {
        let key = Reverse(entry.pack());
        let bucket = (entry.priority >> SPAN) as usize;
        if bucket < self.at {
            let held = std::mem::take(&mut self.near).into_vec();
            let pending = self.bucket(self.at);
            debug_assert!(pending.is_empty());
            *pending = held;
            self.at = bucket;
        }
        if bucket == self.at {
            self.near.push(key);
        } else {
            self.bucket(bucket).push(key);
        }
    }

    fn bucket(&mut self, bucket: usize) -> &mut Vec<Reverse<u128>> {
        if bucket >= self.far.len() {
            self.far.resize_with(bucket + 1, Vec::new);
        }
        &mut self.far[bucket]
    }

    pub(super) fn pop(&mut self) -> Option<Entry> {
        loop {
            if let Some(Reverse(key)) = self.near.pop() {
                return Some(Entry::unpack(key));
            }
            if self.at + 1 >= self.far.len() {
                return None;
            }
            self.at += 1;
            self.near = BinaryHeap::from(std::mem::take(&mut self.far[self.at]));
        }
    }
}
