use std::iter::{self, FusedIterator};

type Link<T> = Option<Box<Node<T>>>;

struct Node<T> {
    data: T,
    next: Link<T>,
}

/// A singly linked list that stores owned values in order.
///
/// Indices start at zero. Adding or removing at the front takes constant
/// time. Indexed access and operations at the back take linear time.
///
/// # Examples
///
/// ```
/// use easy_linked_list::List;
///
/// let mut list: List<_> = [2, 3].into_iter().collect();
/// list.push_front(1);
/// assert_eq!(list.remove_index(1), Some(2));
/// assert_eq!(list.into_iter().collect::<Vec<_>>(), vec![1, 3]);
/// ```
pub struct List<T> {
    head: Link<T>,
    len: usize,
}

impl<T> List<T> {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    /// Returns the number of elements in constant time.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns whether the list is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Appends a value to the back of the list.
    pub fn add(&mut self, data: T) {
        self.push_back(data);
    }

    /// Appends a value to the back of the list in linear time.
    pub fn push_back(&mut self, data: T) {
        self.extend(iter::once(data));
    }

    /// Prepends a value in constant time.
    pub fn push_front(&mut self, data: T) {
        self.head = Some(Box::new(Node {
            data,
            next: self.head.take(),
        }));
        self.len += 1;
    }

    /// Inserts a value at a zero-based index.
    ///
    /// An index equal to the length appends the value. An index greater than
    /// the length returns the supplied value in `Err`.
    pub fn insert(&mut self, index: usize, data: T) -> Result<(), T> {
        match self.link_at_mut(index) {
            Some(link) => {
                *link = Some(Box::new(Node {
                    data,
                    next: link.take(),
                }));
                self.len += 1;
                Ok(())
            }
            None => Err(data),
        }
    }

    /// Removes and returns the first value, or returns `None` if empty.
    pub fn pop_front(&mut self) -> Option<T> {
        self.remove_index(0)
    }

    /// Removes and returns the last value, or returns `None` if empty.
    pub fn pop_back(&mut self) -> Option<T> {
        self.remove_index(self.len.checked_sub(1)?)
    }

    /// Removes and returns a value by zero-based index.
    ///
    /// Returns `None` when the index is outside the list.
    pub fn remove_index(&mut self, index: usize) -> Option<T> {
        let link = self.link_at_mut(index)?;
        let node = link.take()?;
        *link = node.next;
        self.len -= 1;
        Some(node.data)
    }

    // The link at len is the empty slot after the last node.
    fn link_at_mut(&mut self, index: usize) -> Option<&mut Link<T>> {
        if index > self.len {
            return None;
        }
        let mut link = &mut self.head;
        for _ in 0..index {
            link = &mut link.as_mut()?.next;
        }
        Some(link)
    }

    /// Removes all elements.
    pub fn clear(&mut self) {
        // Detach each node before dropping it to avoid recursive destruction.
        while self.pop_front().is_some() {}
    }

    /// Reverses the list in place in linear time without allocating nodes.
    pub fn reverse(&mut self) {
        let mut remaining = self.head.take();
        while let Some(mut node) = remaining {
            remaining = node.next.take();
            node.next = self.head.take();
            self.head = Some(node);
        }
    }

    /// Returns a shared reference to the value at a zero-based index.
    pub fn get_by_index(&self, index: usize) -> Option<&T> {
        self.iter().nth(index)
    }

    /// Returns a mutable reference to the value at a zero-based index.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.iter_mut().nth(index)
    }

    /// Returns a reference to the first value, or `None` if empty.
    pub fn first(&self) -> Option<&T> {
        self.iter().next()
    }

    /// Returns a reference to the last value, or `None` if empty.
    pub fn last(&self) -> Option<&T> {
        self.iter().last()
    }

    /// Returns the zero-based index of the first matching value.
    pub fn get_index(&self, value: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.iter().position(|element| element == value)
    }

    /// Returns the value following the first match, if there is one.
    pub fn next(&self, value: &T) -> Option<&T>
    where
        T: PartialEq,
    {
        let mut elements = self.iter();
        elements.find(|element| *element == value)?;
        elements.next()
    }

    /// Returns whether the first match is at the last index.
    pub fn is_last_index(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.get_index(value).map(|index| index + 1) == Some(self.len)
    }

    /// Collects shared references into a vector in list order.
    pub fn to_array(&self) -> Vec<&T> {
        self.iter().collect()
    }

    /// Iterates over shared references in list order.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
            remaining: self.len,
        }
    }

    /// Iterates over mutable references in list order.
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            next: self.head.as_deref_mut(),
            remaining: self.len,
        }
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<T> Extend<T> for List<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        let mut link = &mut self.head;
        while let Some(node) = link {
            link = &mut node.next;
        }
        for data in values {
            let node = link.insert(Box::new(Node { data, next: None }));
            self.len += 1;
            link = &mut node.next;
        }
    }
}

impl<T> FromIterator<T> for List<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut list = Self::new();
        list.extend(values);
        list
    }
}

/// A shared iterator over a [`List`].
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
    remaining: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.next?;
        self.next = node.next.as_deref();
        self.remaining -= 1;
        Some(&node.data)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}
impl<T> FusedIterator for Iter<'_, T> {}

/// A mutable iterator over a [`List`].
pub struct IterMut<'a, T> {
    next: Option<&'a mut Node<T>>,
    remaining: usize,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.next.take()?;
        self.next = node.next.as_deref_mut();
        self.remaining -= 1;
        Some(&mut node.data)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for IterMut<'_, T> {}
impl<T> FusedIterator for IterMut<'_, T> {}

/// An iterator that consumes a [`List`] and yields its values.
pub struct IntoIter<T> {
    list: List<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.list.pop_front()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.list.len();
        (remaining, Some(remaining))
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}
impl<T> FusedIterator for IntoIter<T> {}

impl<'a, T> IntoIterator for &'a List<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut List<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter { list: self }
    }
}
