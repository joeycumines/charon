//@ no-default-options
//@ charon-args=--deallocate-all-locals
// A literal's allocation outlives the call, including when every element
// is the same and the array is represented by a constant repeat.
pub fn array() -> &'static [u8; 3] {
    b"get"
}

pub fn repeated() -> &'static [u8] {
    b"000"
}

pub fn empty() -> &'static [u8; 0] {
    b""
}
