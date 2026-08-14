
use bytes::Bytes;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct PutPayload(Arc<[Bytes]>);

impl Default for PutPayload {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl PutPayload {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn from_static(s: &'static [u8]) -> Self { panic!("STUB: not implemented") }

    pub fn from_bytes(s: Bytes) -> Self { panic!("STUB: not implemented") }

    pub fn content_length(&self) -> usize { panic!("STUB: not implemented") }

    pub fn iter(&self) -> PutPayloadIter<'_> { panic!("STUB: not implemented") }
}

impl AsRef<[Bytes]> for PutPayload {
    fn as_ref(&self) -> &[Bytes] { panic!("STUB: not implemented") }
}

impl<'a> IntoIterator for &'a PutPayload {
    type Item = &'a Bytes;
    type IntoIter = PutPayloadIter<'a>;

    fn into_iter(self) -> Self::IntoIter { panic!("STUB: not implemented") }
}

impl IntoIterator for PutPayload {
    type Item = Bytes;
    type IntoIter = PutPayloadIntoIter;

    fn into_iter(self) -> Self::IntoIter { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct PutPayloadIter<'a>(std::slice::Iter<'a, Bytes>);

impl<'a> Iterator for PutPayloadIter<'a> {
    type Item = &'a Bytes;

    fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }

    fn size_hint(&self) -> (usize, Option<usize>) { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct PutPayloadIntoIter {
    payload: PutPayload,
    idx: usize,
}

impl Iterator for PutPayloadIntoIter {
    type Item = Bytes;

    fn next(&mut self) -> Option<Self::Item> { panic!("STUB: not implemented") }

    fn size_hint(&self) -> (usize, Option<usize>) { panic!("STUB: not implemented") }
}

impl From<Bytes> for PutPayload {
    fn from(value: Bytes) -> Self { panic!("STUB: not implemented") }
}

impl From<Vec<u8>> for PutPayload {
    fn from(value: Vec<u8>) -> Self { panic!("STUB: not implemented") }
}

impl From<&'static str> for PutPayload {
    fn from(value: &'static str) -> Self { panic!("STUB: not implemented") }
}

impl From<&'static [u8]> for PutPayload {
    fn from(value: &'static [u8]) -> Self { panic!("STUB: not implemented") }
}

impl From<String> for PutPayload {
    fn from(value: String) -> Self { panic!("STUB: not implemented") }
}

impl FromIterator<u8> for PutPayload {
    fn from_iter<T: IntoIterator<Item = u8>>(iter: T) -> Self { panic!("STUB: not implemented") }
}

impl FromIterator<Bytes> for PutPayload {
    fn from_iter<T: IntoIterator<Item = Bytes>>(iter: T) -> Self { panic!("STUB: not implemented") }
}

impl From<PutPayload> for Bytes {
    fn from(value: PutPayload) -> Self { panic!("STUB: not implemented") }
}

#[derive(Debug)]
pub struct PutPayloadMut {
    len: usize,
    completed: Vec<Bytes>,
    in_progress: Vec<u8>,
    block_size: usize,
}

impl Default for PutPayloadMut {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl PutPayloadMut {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn with_block_size(self, block_size: usize) -> Self { panic!("STUB: not implemented") }

    pub fn extend_from_slice(&mut self, slice: &[u8]) { panic!("STUB: not implemented") }

    pub fn push(&mut self, bytes: Bytes) { panic!("STUB: not implemented") }

    #[inline]
    pub fn is_empty(&self) -> bool { panic!("STUB: not implemented") }

    #[inline]
    pub fn content_length(&self) -> usize { panic!("STUB: not implemented") }

    pub fn freeze(mut self) -> PutPayload { panic!("STUB: not implemented") }
}

impl From<PutPayloadMut> for PutPayload {
    fn from(value: PutPayloadMut) -> Self { panic!("STUB: not implemented") }
}

#[cfg(test)]
mod test {
    use crate::PutPayloadMut;

    #[test]
    fn test_put_payload() {
        let mut chunk = PutPayloadMut::new().with_block_size(23);
        chunk.extend_from_slice(&[1; 16]);
        chunk.extend_from_slice(&[2; 32]);
        chunk.extend_from_slice(&[2; 5]);
        chunk.extend_from_slice(&[2; 21]);
        chunk.extend_from_slice(&[2; 40]);
        chunk.extend_from_slice(&[0; 0]);
        chunk.push("foobar".into());

        let payload = chunk.freeze();
        assert_eq!(payload.content_length(), 120);

        let chunks = payload.as_ref();
        assert_eq!(chunks.len(), 6);

        assert_eq!(chunks[0].len(), 23);
        assert_eq!(chunks[1].len(), 25); 
        assert_eq!(chunks[2].len(), 23);
        assert_eq!(chunks[3].len(), 23);
        assert_eq!(chunks[4].len(), 20);
        assert_eq!(chunks[5].len(), 6);
    }

    #[test]
    fn test_content_length() {
        let mut chunk = PutPayloadMut::new();
        chunk.push(vec![0; 23].into());
        assert_eq!(chunk.content_length(), 23);
        chunk.extend_from_slice(&[0; 4]);
        assert_eq!(chunk.content_length(), 27);
        chunk.push(vec![0; 121].into());
        assert_eq!(chunk.content_length(), 148);
        let payload = chunk.freeze();
        assert_eq!(payload.content_length(), 148);
    }
}
