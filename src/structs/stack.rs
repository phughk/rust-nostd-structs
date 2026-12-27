//! Last-in, first-out storage with a fixed capacity.

use arrayvec::ArrayVec;

/// A stack holding up to `N` values inline, without a heap allocation.
///
/// Values can also be mutable references:
/// ```
/// use nostd_structs::structs::Stack;
///
/// let mut value = 1;
/// let mut stack = Stack::<&mut i32, 2>::new();
/// stack.push(&mut value).unwrap();
/// *stack.pop().unwrap() += 1;
/// drop(stack);
/// assert_eq!(value, 2);
/// ```
#[derive(Debug, Clone)]
pub struct Stack<T, const N: usize> {
    data: ArrayVec<T, N>,
}

impl<T, const N: usize> Stack<T, N> {
    /// Create an empty stack.
    pub const fn new() -> Self {
        Self {
            data: ArrayVec::new_const(),
        }
    }

    /// Push a value or return it unchanged if the stack is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        self.data.try_push(value).map_err(|err| err.element())
    }

    /// Remove the most recently pushed value, or return `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    /// Borrow the top value without removing it.
    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    /// Mutably borrow the top value without removing it.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.data.last_mut()
    }

    /// Return the number of values on the stack.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Return the maximum number of values this stack can hold.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Return whether there are no values on the stack.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Return whether the next push would fail.
    pub fn is_full(&self) -> bool {
        self.data.is_full()
    }
}

impl<T, const N: usize> Default for Stack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Stack;
    use std::string::String;

    #[test]
    fn overflow_returns_ownership_and_preserves_order() {
        let mut stack = Stack::<String, 2>::new();
        assert_eq!(stack.capacity(), 2);
        assert!(stack.is_empty());
        assert_eq!(stack.peek(), None);
        stack.push("first".into()).unwrap();
        stack.push("second".into()).unwrap();
        assert!(stack.is_full());
        let rejected = stack.push("third".into()).unwrap_err();
        assert_eq!(rejected, "third");
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.peek().unwrap(), "second");
        stack.peek_mut().unwrap().push('!');
        assert_eq!(stack.pop().unwrap(), "second!");
        stack.push(rejected).unwrap();
        assert_eq!(stack.pop().unwrap(), "third");
        assert_eq!(stack.pop().unwrap(), "first");
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn zero_capacity_is_both_empty_and_full() {
        let mut stack = Stack::<u8, 0>::default();
        assert!(stack.is_empty());
        assert!(stack.is_full());
        assert_eq!(stack.push(1), Err(1));
        assert_eq!(stack.peek_mut(), None);
        assert_eq!(stack.pop(), None);
    }
}
