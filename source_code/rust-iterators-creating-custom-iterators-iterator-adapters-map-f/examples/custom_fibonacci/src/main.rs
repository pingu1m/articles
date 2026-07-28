/// A custom struct that generates Fibonacci numbers.
///
/// This demonstrates how to implement the `Iterator` trait on a custom type,
/// giving you full control over the sequence of values produced.
struct Fibonacci {
 /// The current value in the sequence.
 current: u64,
 /// The next value in the sequence.
 next: u64,
}

impl Fibonacci {
 /// Creates a new Fibonacci iterator starting at 0, 1.
 fn new() -> Self {
 Fibonacci {
 current: 0,
 next: 1,
 }
 }
}

/// Implementing `Iterator` for `Fibonacci` allows us to use all of the
/// powerful iterator adapters (`.take()`, `.map()`, `.filter()`, etc.)
/// on our custom sequence.
impl Iterator for Fibonacci {
 // The type of item produced by this iterator.
 type Item = u64;

 /// Advances the iterator and returns the next Fibonacci number.
 ///
 /// Each call computes the subsequent value by summing the two
 /// most recent numbers in the sequence.
 fn next(&mut self) -> Option<Self::Item> {
 let value = self.current;

 // Update state: shift (current, next) -> (next, current + next)
 let new_next = self.current + self.next;
 self.current = self.next;
 self.next = new_next;

 // Fibonacci never ends, so we always return Some.
 Some(value)
 }
}

fn main() {
 // Take the first 10 Fibonacci numbers and collect them into a Vec.
 let fibs: Vec<u64> = Fibonacci::new().take(10).collect();

 println!("First 10 Fibonacci numbers: {:?}", fibs);
 // Output: First 10 Fibonacci numbers: [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
}

#[cfg(test)]
mod tests {
 use super::*;

 #[test]
 fn first_ten_fibonacci_numbers() {
 let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
 assert_eq!(fibs, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
 }

 #[test]
 fn fibonacci_starts_at_zero() {
 let mut fib = Fibonacci::new();
 assert_eq!(fib.next(), Some(0));
 }

 #[test]
 fn fibonacci_second_value_is_one() {
 let mut fib = Fibonacci::new();
 fib.next(); // skip 0
 assert_eq!(fib.next(), Some(1));
 }

 #[test]
 fn fibonacci_is_infinite() {
 // Verify we can take a large number of values without panicking.
 let count = Fibonacci::new().take(50).count();
 assert_eq!(count, 50);
 }
}
