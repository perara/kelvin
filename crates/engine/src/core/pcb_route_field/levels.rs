use std::collections::BTreeMap;

use super::open::{pack_spot, unpack_spot};

pub(super) type Spot = (u8, i32, i32);

#[derive(Default)]
pub(super) struct Levels {
    level: (u32, u32),
    now: Vec<u64>,
    next: Vec<u64>,
    later: BTreeMap<(u32, u32), Vec<u64>>,
}

impl Levels {
    pub(super) fn push(&mut self, worst: u32, steps: u32, spot: Spot) {
        let spot = pack_spot(spot);
        if (worst, steps) == (self.level.0, self.level.1 + 1) {
            self.next.push(spot);
        } else {
            self.later.entry((worst, steps)).or_default().push(spot);
        }
    }

    pub(super) fn pop(&mut self) -> Option<(u32, u32, Spot)> {
        if self.now.is_empty() {
            let after = (self.level.0, self.level.1 + 1);
            if !self.next.is_empty() {
                if self.later.first_key_value().is_some_and(|(&key, _)| key <= after) {
                    let held = std::mem::take(&mut self.next);
                    match self.later.entry(after) {
                        std::collections::btree_map::Entry::Vacant(entry) => { entry.insert(held); }
                        std::collections::btree_map::Entry::Occupied(mut entry) => entry.get_mut().extend(held),
                    }
                } else {
                    std::mem::swap(&mut self.now, &mut self.next);
                    self.level = after;
                }
            }
            if self.now.is_empty() {
                let (level, spots) = self.later.pop_first()?;
                self.level = level;
                self.now = spots;
            }
            self.now.sort_unstable_by_key(|&spot| std::cmp::Reverse(spot));
        }
        let spot = unpack_spot(self.now.pop()?);
        Some((self.level.0, self.level.1, spot))
    }
}
