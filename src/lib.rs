#![doc = include_str!("../README.md")]

/// The linked list and its iterator types.
pub mod easy_linked_list;

pub use easy_linked_list::{IntoIter, Iter, IterMut, List};
