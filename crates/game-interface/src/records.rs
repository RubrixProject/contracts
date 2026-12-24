//! Lists of records with a kind and a length. Inbox and commands are both such lists.
//!
//! Each record is a [`Head`], its payload, and zeros up to the next multiple of 8. A reader can
//! therefore skip a record it does not know. When a length points outside the list, nothing after
//! it can be trusted, so reading ends with an error.

use alloc::vec::Vec;
use bytemuck::{Pod, Zeroable};

/// Every record starts at a multiple of this.
pub const ALIGN: usize = 8;

/// The first 8 bytes of a record.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub struct Head {
    pub kind: u16,
    /// Always zero.
    pub reserved: u16,
    /// Bytes of the payload, without the zeros after it.
    pub bytes: u32,
}

/// One record of a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record<'a> {
    pub kind: u16,
    pub payload: &'a [u8],
}

impl Record<'_> {
    /// Reads a payload that consists of exactly one `T`.
    pub fn read<T: Pod>(&self) -> Option<T> {
        (self.payload.len() == size_of::<T>()).then(|| bytemuck::pod_read_unaligned(self.payload))
    }
}

/// A list that cannot be read to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken {
    /// Where in the list the unreadable record starts.
    pub at: usize,
    /// Bytes the record needs, as far as that is known.
    pub needs: u64,
    /// Bytes that are left.
    pub left: usize,
}

impl core::fmt::Display for Broken {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "the record at byte {} needs {} bytes, but only {} are left", self.at, self.needs, self.left)
    }
}

/// Goes through a list. After an error it ends.
pub struct Records<'a> {
    list: &'a [u8],
    at: usize,
}

impl<'a> Records<'a> {
    pub fn new(list: &'a [u8]) -> Records<'a> {
        Records { list, at: 0 }
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Result<Record<'a>, Broken>;

    fn next(&mut self) -> Option<Self::Item> {
        let at = self.at;
        let rest = self.list.get(at..).filter(|r| !r.is_empty())?;
        self.at = self.list.len();
        let Some((head, body)) = rest.split_at_checked(size_of::<Head>()) else {
            return Some(Err(Broken { at, needs: size_of::<Head>() as u64, left: rest.len() }));
        };
        let head: Head = bytemuck::pod_read_unaligned(head);
        // Computed with 64 bits, so that no length can overflow on any system.
        let padded = (u64::from(head.bytes)).next_multiple_of(ALIGN as u64);
        if padded > body.len() as u64 {
            return Some(Err(Broken { at, needs: padded + size_of::<Head>() as u64, left: rest.len() }));
        }
        self.at = at + size_of::<Head>() + padded as usize;
        Some(Ok(Record { kind: head.kind, payload: &body[..head.bytes as usize] }))
    }
}

/// Adds one record. The payload is the parts one after the other.
///
/// # Panics
/// If the payload is longer than 4 GB, which no list can hold.
pub fn append(list: &mut Vec<u8>, kind: u16, parts: &[&[u8]]) {
    let bytes = parts.iter().map(|p| p.len()).sum::<usize>();
    let head = Head { kind, reserved: 0, bytes: u32::try_from(bytes).expect("a record is smaller than 4 GB") };
    list.extend_from_slice(bytemuck::bytes_of(&head));
    for part in parts {
        list.extend_from_slice(part);
    }
    list.resize(list.len().next_multiple_of(ALIGN), 0);
}
