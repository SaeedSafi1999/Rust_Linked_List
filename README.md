# easy_linked_list

A generic singly linked list for Rust with zero-based indexing and no external dependencies.

```rust
use easy_linked_list::List;

let mut list: List<_> = [2, 3].into_iter().collect();
list.push_front(1);
list.push_back(4);
assert_eq!(list.len(), 4);
assert_eq!(list.remove_index(0), Some(1));

for value in &mut list {
    *value *= 10;
}

assert_eq!(list.into_iter().collect::<Vec<_>>(), vec![20, 30, 40]);
```

- Use `new`, `default`, or `collect` to create a list. Use `extend` to append multiple values in order.
- Use `push_front`, `push_back`, and `insert` to add values. `insert` accepts indices up to and including `len()` and returns the supplied value in `Err` for larger indices.
- Use `pop_front`, `pop_back`, `remove_index`, and `clear` to remove values. Removal by an invalid index returns `None`.
- Use `get_by_index` or `get_mut` for indexed access, or `iter` and `iter_mut` to visit values in order. `reverse` reverses the list in place.
- The original module path `easy_linked_list::easy_linked_list::List` and methods such as `add` remain available. `to_array` returns a `Vec<&T>`. Searches by value use the first match.

Length checks and front operations take O(1). Access by index takes time proportional to the index, and operations at the back take O(n) for a list of length n. Building a list with `collect` takes O(n).
