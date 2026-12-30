/// Single byte difference between two buffers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteDiff {
    pub offset: usize,
    pub left: Option<u8>,
    pub right: Option<u8>,
}

/// Computes a byte-by-byte diff between `left` and `right`.
pub fn diff_bytes(left: &[u8], right: &[u8]) -> Vec<ByteDiff> {
    let max_len = left.len().max(right.len());
    let mut diffs = Vec::new();
    for i in 0..max_len {
        let l = left.get(i).copied();
        let r = right.get(i).copied();
        if l != r {
            diffs.push(ByteDiff {
                offset: i,
                left: l,
                right: r,
            });
        }
    }
    diffs
}