use easy_linked_list::List;

#[test]
fn legacy_api_preserves_order_and_first_match() {
    let mut list = easy_linked_list::easy_linked_list::List::new();
    for value in [10, 20, 30, 10] {
        list.add(value);
    }

    assert_eq!(list.first(), Some(&10));
    assert_eq!(list.last(), Some(&10));
    assert_eq!(list.get_by_index(1), Some(&20));
    assert_eq!(list.get_by_index(4), None);
    assert_eq!(list.get_index(&10), Some(0));
    assert_eq!(list.get_index(&99), None);
    assert_eq!(list.next(&10), Some(&20));
    assert_eq!(list.next(&99), None);
    assert!(!list.is_last_index(&10));

    assert_eq!(list.remove_index(1), Some(20));
    assert_eq!(list.to_array(), vec![&10, &30, &10]);
    assert_eq!(list.remove_index(0), Some(10));
    assert_eq!(list.next(&10), None);
    assert!(list.is_last_index(&10));
}

#[test]
fn remove_index_handles_the_head_and_out_of_bounds() {
    let mut list = List::new();
    list.add(10);
    list.add(20);

    assert_eq!(list.remove_index(0), Some(10));
    assert_eq!(list.remove_index(1), None);
    assert_eq!(list.remove_index(usize::MAX), None);
    assert_eq!(list.remove_index(0), Some(20));
    assert_eq!(list.remove_index(0), None);
    assert!(list.is_empty());
}

#[test]
fn front_and_back_operations_track_length() {
    let mut list = List::default();
    assert!(list.is_empty());
    assert_eq!(list.first(), None);
    assert_eq!(list.last(), None);
    assert_eq!(list.pop_front(), None);
    assert_eq!(list.pop_back(), None);

    list.push_back(2);
    list.push_front(1);
    list.push_back(3);
    assert_eq!(list.len(), 3);

    assert_eq!(list.pop_front(), Some(1));
    assert_eq!(list.pop_back(), Some(3));
    assert_eq!(list.pop_back(), Some(2));
    assert_eq!(list.len(), 0);

    list.push_front(4);
    assert_eq!(list.first(), Some(&4));
    assert_eq!(list.last(), Some(&4));
    list.clear();
    assert!(list.is_empty());
    list.push_back(5);
    assert_eq!(list.to_array(), vec![&5]);
}

#[test]
fn insert_accepts_all_valid_positions_and_returns_rejected_values() {
    let mut list = List::new();
    assert_eq!(list.insert(0, String::from("b")), Ok(()));
    assert_eq!(list.insert(0, String::from("a")), Ok(()));
    assert_eq!(list.insert(2, String::from("d")), Ok(()));
    assert_eq!(list.insert(2, String::from("c")), Ok(()));
    assert_eq!(list.insert(5, String::from("e")), Err(String::from("e")));

    assert_eq!(list.len(), 4);
    assert!(list.get_mut(4).is_none());
    list.get_mut(2).unwrap().push('!');
    assert_eq!(
        list.iter().map(String::as_str).collect::<Vec<_>>(),
        ["a", "b", "c!", "d"]
    );
}

#[test]
fn iterators_yield_values_in_order_and_report_remaining_length() {
    let mut list: List<_> = (1..=2).collect();
    list.extend(3..=4);
    assert_eq!(
        (&list).into_iter().copied().collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );

    let mut shared = list.iter();
    assert_eq!(shared.next(), Some(&1));
    assert_eq!(shared.len(), 3);
    assert_eq!(shared.copied().collect::<Vec<_>>(), [2, 3, 4]);

    let mut mutable = (&mut list).into_iter();
    *mutable.next().unwrap() *= 10;
    assert_eq!(mutable.len(), 3);
    for value in mutable {
        *value *= 10;
    }

    let mut owned = list.into_iter();
    assert_eq!(owned.next(), Some(10));
    assert_eq!(owned.len(), 3);
    assert_eq!(owned.by_ref().collect::<Vec<_>>(), [20, 30, 40]);
    assert_eq!(owned.len(), 0);
    assert_eq!(owned.next(), None);
}

#[test]
fn reverse_handles_empty_and_populated_lists() {
    let mut list = List::new();
    list.reverse();
    assert!(list.is_empty());

    list.push_front(1);
    list.reverse();
    assert_eq!(list.to_array(), vec![&1]);

    list.extend([2, 3]);
    list.reverse();
    assert_eq!(list.len(), 3);
    assert_eq!(list.pop_front(), Some(3));
    assert_eq!(list.pop_back(), Some(1));
    assert_eq!(list.first(), Some(&2));
}

#[test]
fn clear_and_drop_release_long_lists_iteratively() {
    let dropped = std::cell::Cell::new(0);
    struct CountDrop<'a>(&'a std::cell::Cell<usize>);
    impl Drop for CountDrop<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let count = 100_000;
    let mut list: List<_> = (0..count).map(|_| CountDrop(&dropped)).collect();
    list.clear();
    assert_eq!(dropped.get(), count);
    assert!(list.is_empty());

    list.extend((0..count).map(|_| CountDrop(&dropped)));
    let mut owned = list.into_iter();
    drop(owned.next());
    assert_eq!(dropped.get(), count + 1);
    drop(owned);
    assert_eq!(dropped.get(), count * 2);
}
