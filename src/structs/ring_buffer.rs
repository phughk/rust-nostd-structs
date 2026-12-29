//! Fixed-capacity circular buffer.

/// A fixed-capacity FIFO buffer that overwrites the oldest value when full.
///
/// Values are stored inline. Both pushing and popping take constant time.
///
/// ```
/// use nostd_structs::structs::RingBuffer;
///
/// let mut readings = RingBuffer::<_, 2>::new();
/// assert_eq!(readings.push(20), None);
/// assert_eq!(readings.push(21), None);
/// assert_eq!(readings.push(22), Some(20));
/// assert_eq!(readings.pop(), Some(21));
/// ```
pub struct RingBuffer<T, const N: usize> {
    slots: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T, const N: usize> RingBuffer<T, N> {
    /// Create an empty buffer with space for `N` values.
    pub const fn new() -> Self {
        Self {
            slots: [const { None }; N],
            head: 0,
            len: 0,
        }
    }

    /// The maximum number of values the buffer can hold.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// The number of values currently stored.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether there are no values to pop.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether the next push will return a value.
    pub const fn is_full(&self) -> bool {
        self.len == N
    }

    /// Append a value, returning the oldest value if the buffer was full.
    /// A zero-capacity buffer returns the input immediately.
    pub fn push(&mut self, value: T) -> Option<T> {
        if N == 0 {
            return Some(value);
        }
        // When full, the next write wraps around to the oldest slot.
        let tail = (self.head + self.len) % N;
        let evicted = self.slots[tail].replace(value);
        if self.is_full() {
            self.head = (self.head + 1) % N;
        } else {
            self.len += 1;
        }
        evicted
    }

    /// Remove and return the oldest value, or `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = self.slots[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        value
    }
}

impl<T, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    use crate::structs::RingBuffer;

    #[test]
    fn single_slot_can_be_reused_without_copying_values() {
        use std::string::String;

        let mut buffer = RingBuffer::<String, 1>::default();
        assert_eq!(buffer.capacity(), 1);
        assert!(buffer.is_empty());
        assert_eq!(buffer.push(String::from("first")), None);
        assert!(buffer.is_full());
        let old = buffer.push(String::from("second"));
        assert_eq!(old.as_deref(), Some("first"));
        assert_eq!(buffer.len(), 1);
        assert_eq!(buffer.pop().as_deref(), Some("second"));
        assert!(buffer.is_empty());
        assert!(!buffer.is_full());
    }

    #[test]
    fn zero_capacity_returns_the_input() {
        let mut buffer = RingBuffer::<_, 0>::new();
        assert_eq!(buffer.push(7), Some(7));
        assert_eq!(buffer.pop(), None);
    }

    #[test]
    fn overwrites_only_the_oldest_value_after_wrapping() {
        let mut buffer = RingBuffer::<_, 3>::new();
        assert_eq!(buffer.pop(), None);
        assert_eq!(buffer.push(1), None);
        assert_eq!(buffer.push(2), None);
        assert_eq!(buffer.pop(), Some(1));
        assert_eq!(buffer.push(3), None);
        assert_eq!(buffer.push(4), None);
        assert_eq!(buffer.push(5), Some(2));
        assert_eq!(buffer.pop(), Some(3));
        assert_eq!(buffer.pop(), Some(4));
        assert_eq!(buffer.pop(), Some(5));
        assert_eq!(buffer.pop(), None);
    }
}
