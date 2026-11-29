use std::{
    collections::{HashMap, HashSet},
    hash::{BuildHasherDefault, Hasher},
};

/// Indicate that the value is already hashed, can can be used as is for hashmaps.
pub trait IdentityHash {}

pub type IdentityMap<K, V> = HashMap<K, V, BuildHasherDefault<IdentityHasher>>;
pub type IdentitySet<K> = HashSet<K, BuildHasherDefault<IdentityHasher>>;

#[derive(Default)]
pub struct IdentityHasher(u64);
impl Hasher for IdentityHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 = u64::from_ne_bytes(bytes.try_into().expect("Bytes bigger than u64!"));
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}
