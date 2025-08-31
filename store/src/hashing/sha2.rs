use digest::DynDigest;
use sha2::Digest;

use crate::hashing::{ObjectHasher, ObjectHasherFactory};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Sha2256Factory;

impl ObjectHasherFactory for Sha2256Factory {
    type Hasher = Sha2256Hasher;

    fn create_hasher(&self) -> Self::Hasher {
        Sha2256Hasher {
            hasher: sha2::Sha256::new(),
        }
    }
    fn output_size(&self) -> usize {
        32
    }

    fn name(&self) -> &'static str {
        "sha2-256"
    }
}

pub struct Sha2256Hasher {
    hasher: sha2::Sha256,
}

impl ObjectHasher for Sha2256Hasher {
    fn output_size(&self) -> usize {
        self.hasher.output_size()
    }

    fn update_hash(&mut self, data: &[u8]) {
        Digest::update(&mut self.hasher, data);
    }
    fn finish(self) -> Vec<u8> {
        self.hasher.finalize().to_vec()
    }
    fn finish_into(self, dest: &mut Vec<u8>)
    where
        Self: Sized,
    {
        // TODO: Directly write the result into the destination
        dest.clear();
        dest.extend_from_slice(&self.hasher.finalize());
    }
}
