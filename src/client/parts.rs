
use crate::multipart::PartId;
use parking_lot::Mutex;

#[derive(Debug, Default)]
pub(crate) struct Parts(Mutex<Vec<(usize, PartId)>>);

impl Parts {
    
    pub(crate) fn put(&self, part_idx: usize, id: PartId) { panic!("STUB: not implemented") }

    pub(crate) fn finish(&self, expected: usize) -> crate::Result<Vec<PartId>> { panic!("STUB: not implemented") }
}
