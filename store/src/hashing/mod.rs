mod sha2;

pub use crate::hashing::sha2::*;
pub trait ObjectHasherFactory {
    type Hasher: ObjectHasher;
    fn create_hasher(&self) -> Self::Hasher;

    fn output_size(&self) -> usize {
        self.create_hasher().output_size()
    }
    fn name(&self) -> &'static str;
}
pub trait ObjectHasher {
    fn output_size(&self) -> usize;
    fn update_hash(&mut self, data: &[u8]);

    fn finish(self) -> Vec<u8>
    where
        Self: Sized;

    fn finish_into(self, dest: &mut Vec<u8>)
    where
        Self: Sized,
    {
        (*dest) = self.finish();
    }
}
