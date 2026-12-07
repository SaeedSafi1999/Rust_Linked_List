# easy_linked_list

`easy_linked_list` is a generic singly linked list for Rust. It owns its values, preserves their order, and uses zero-based indexing. It has no external dependencies.

- [Quick start](#quick-start)
- [Create a list and check its length](#create-a-list-and-check-its-length)
- [Insert, remove, and reorder values](#insert-remove-and-reorder-values)
- [Read, update, and find values](#read-update-and-find-values)
- [Iterate over a list](#iterate-over-a-list)

## Quick start

To use this checkout from a neighboring Cargo project, add this dependency and adjust the path to match your directory layout.

```toml
[dependencies]
easy_linked_list = { path = "../Rust_Linked_List" }
```

Import `List` from the crate root. The original import path, `easy_linked_list::easy_linked_list::List`, also works.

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

## Create a list and check its length

| Function | What it returns | Time |
| --- | --- | --- |
| `List::new()` | An empty `List<T>`. | O(1) |
| `List::default()` | An empty `List<T>` via the `Default` trait. | O(1) |
| `List::from_iter(values)` | A `List<T>` containing the supplied values in iteration order. You can also call `collect::<List<_>>()` on an iterator. | O(m) |
| `list.len()` | The number of elements as a `usize`. | O(1) |
| `list.is_empty()` | `true` if the list has no elements. | O(1) |

Here, `m` is the number of input values. The empty constructors work for any element type, including types without their own `Default` implementation.

```rust
use easy_linked_list::List;

let empty = List::<String>::new();
assert!(empty.is_empty());
assert_eq!(List::<u32>::default().len(), 0);

let list = List::from_iter([10, 20, 30]);
assert_eq!(list.len(), 3);
```

## Insert, remove, and reorder values

These operations use a mutable list. The tables use `n` for the current list length, `m` for the number of input values, and `i` for a valid index in indexed operations.

| Function | Behavior | Time |
| --- | --- | --- |
| `list.push_front(value)` | Inserts a value at index zero. | O(1) |
| `list.push_back(value)` | Appends a value to the end. | O(n) |
| `list.add(value)` | Appends a value to the end, just like `push_back`. | O(n) |
| `list.insert(index, value)` | Inserts before the current element at `index`, or appends when `index == len()`. Returns `Ok(())` on success or `Err(value)` for a larger index. A rejected insert leaves the list unchanged. | O(i + 1) |
| `list.extend(values)` | Appends all input values in iteration order via the `Extend` trait. | O(n + m) |
| `list.pop_front()` | Removes the first value and returns it as `Some(value)`. Returns `None` if empty. | O(1) |
| `list.pop_back()` | Removes the last value and returns it as `Some(value)`. Returns `None` if empty. | O(n) |
| `list.remove_index(index)` | Removes the value at `index` and returns it as `Some(value)`. Returns `None` when `index >= len()`. | O(i + 1) |
| `list.clear()` | Drops all values and leaves an empty list that can be reused. | O(n) |
| `list.reverse()` | Reverses the list in place without allocating new nodes. | O(n) |

`add`, `push_front`, `push_back`, `extend`, `clear`, and `reverse` return `()`. The time estimates count list operations and exclude work done by user-defined iterators and value destructors.

```rust
use easy_linked_list::List;

let mut list = List::new();
list.add(2);
list.push_front(1);
list.push_back(4);
assert_eq!(list.insert(2, 3), Ok(()));
assert_eq!(list.insert(5, 99), Err(99));
list.extend([5, 6]);

assert_eq!(list.pop_front(), Some(1));
assert_eq!(list.pop_back(), Some(6));
assert_eq!(list.remove_index(1), Some(3));

list.reverse();
assert_eq!(list.to_array(), vec![&5, &4, &2]);
list.clear();
assert!(list.is_empty());
assert_eq!(list.pop_back(), None);
```

## Read, update, and find values

| Function | Return type | Behavior | Time |
| --- | --- | --- | --- |
| `list.first()` | `Option<&T>` | Borrows the first value. Returns `None` if empty. | O(1) |
| `list.last()` | `Option<&T>` | Borrows the last value. Returns `None` if empty. | O(n) |
| `list.get_by_index(index)` | `Option<&T>` | Borrows the value at a zero-based index. Returns `None` when out of range. | O(i + 1) |
| `list.get_mut(index)` | `Option<&mut T>` | Borrows the value mutably so you can update it in place. Returns `None` when out of range. | O(i + 1) |
| `list.get_index(&value)` | `Option<usize>` | Returns the index of the first matching value, or `None` if absent. | O(n) worst case |
| `list.next(&value)` | `Option<&T>` | Borrows the value immediately after the first match. Returns `None` if no value matches or the first match is last. | O(n) worst case |
| `list.is_last_index(&value)` | `bool` | Returns `true` if the first match is the last element. Returns `false` if the value is absent. | O(n) worst case |
| `list.to_array()` | `Vec<&T>` | Collects shared references into a vector in list order. It allocates space for the references and requires no cloning of the values. | O(n) |

`get_index`, `next`, and `is_last_index` require `T: PartialEq`. If a value occurs more than once, all three use its earliest occurrence. Search time counts comparisons and assumes each comparison takes constant time.

```rust
use easy_linked_list::List;

let mut list = List::from_iter([10, 20, 10]);
assert_eq!(list.first(), Some(&10));
assert_eq!(list.last(), Some(&10));
assert_eq!(list.get_by_index(1), Some(&20));
assert_eq!(list.get_by_index(3), None);
assert_eq!(list.get_index(&10), Some(0));
assert_eq!(list.next(&10), Some(&20));
assert!(!list.is_last_index(&10));

if let Some(value) = list.get_mut(0) {
    *value = 30;
}

assert!(list.is_last_index(&10));
assert_eq!(list.next(&10), None);
assert_eq!(list.to_array(), vec![&30, &20, &10]);
```

## Iterate over a list

| Call | Iterator | Item | Ownership |
| --- | --- | --- | --- |
| `list.iter()` or `(&list).into_iter()` | `Iter<'_, T>` | `&T` | Borrows the list for reading. Also used by `for value in &list`. |
| `list.iter_mut()` or `(&mut list).into_iter()` | `IterMut<'_, T>` | `&mut T` | Borrows the list for in-place updates. Also used by `for value in &mut list`. |
| `list.into_iter()` | `IntoIter<T>` | `T` | Takes ownership of the list and yields values in order. Dropping this iterator drops any remaining values. |

All three iterator types support these operations in O(1) time.

| Iterator method | Behavior |
| --- | --- |
| `next()` | Returns the next item wrapped in `Some`, or `None` when exhausted. Further calls after exhaustion keep returning `None`. |
| `size_hint()` | Returns `(remaining, Some(remaining))`, with both bounds equal to the exact number of remaining items. |
| `len()` | Returns the number of remaining items via `ExactSizeIterator`. |

Creating any of these iterators takes O(1) time. Walking the entire list takes O(n) time. The `List::next(&value)` method searches the list by value. The iterator's `next()` advances its current position by one item.

```rust
use easy_linked_list::List;

let mut list = List::from_iter([String::from("a"), String::from("b")]);

let mut shared = list.iter();
assert_eq!(shared.len(), 2);
assert_eq!(shared.next().map(String::as_str), Some("a"));
assert_eq!(shared.size_hint(), (1, Some(1)));

for value in list.iter_mut() {
    value.push('!');
}

let mut owned = list.into_iter();
assert_eq!(owned.next(), Some(String::from("a!")));
assert_eq!(owned.next(), Some(String::from("b!")));
assert_eq!(owned.next(), None);
assert_eq!(owned.next(), None);
```

A list releases its elements automatically when it goes out of scope. Element cleanup is iterative, including when you drop a partially consumed owning iterator.
