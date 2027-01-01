//! Byte-bounded LRU of immutable decoded upload buffers, not GPU texture names.
use std::{collections::VecDeque, rc::Rc};

pub const CACHE_LIMIT: usize = 48 * 1024 * 1024;

#[derive(Default)]
pub struct Cache {
    entries: VecDeque<(usize, Rc<Vec<u8>>)>,
    bytes: usize,
}

impl Cache {
    pub fn get(&mut self, key: usize) -> Option<Rc<Vec<u8>>> {
        let pos = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(pos).unwrap();
        let result = entry.1.clone();
        self.entries.push_back(entry);
        Some(result)
    }

    // Evict before decoding to avoid retaining a full old cache during decode.
    pub fn reserve(&mut self, incoming: usize) {
        while self.bytes.saturating_add(incoming) > CACHE_LIMIT {
            let Some((_, bytes)) = self.entries.pop_front() else { break };
            self.bytes -= bytes.len();
        }
    }

    pub fn insert(&mut self, key: usize, bytes: Rc<Vec<u8>>) {
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            self.bytes -= self.entries.remove(pos).unwrap().1.len();
        }
        self.reserve(bytes.len());
        if bytes.len() <= CACHE_LIMIT {
            self.bytes += bytes.len();
            self.entries.push_back((key, bytes));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_promotes_and_budget_evicts_oldest() {
        let mut c = Cache::default();
        let data = Rc::new(vec![0; CACHE_LIMIT / 2]);
        c.insert(1, data.clone()); c.insert(2, data.clone());
        assert!(c.get(1).is_some());
        c.insert(3, data);
        assert!(c.get(2).is_none());
        assert!(c.get(1).is_some() && c.get(3).is_some());
        assert_eq!(c.bytes, CACHE_LIMIT);
    }
    #[test]
    fn replacement_counts_bytes_once_and_reserve_releases() {
        let mut c = Cache::default();
        c.insert(1, Rc::new(vec![0; 8]));
        c.insert(1, Rc::new(vec![1; 16]));
        assert_eq!(c.bytes, 16);
        assert_eq!(c.get(1).unwrap()[0], 1);
        c.reserve(CACHE_LIMIT);
        assert_eq!(c.bytes, 0);
        assert!(c.get(1).is_none());
    }
}
