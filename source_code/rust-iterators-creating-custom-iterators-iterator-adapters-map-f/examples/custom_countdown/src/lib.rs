/// A countdown iterator that yields values from `start` down to 0 (inclusive).
///
/// Demonstrates how to implement the `Iterator` trait on a custom struct,
/// using `Option`-based termination to signal when iteration is complete.
pub struct Countdown {
    current: Option<u32>,
}

impl Countdown {
    /// Creates a new `Countdown` starting from the given value.
    pub fn new(start: u32) -> Self {
        Countdown {
            current: Some(start),
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    /// Returns the next value in the countdown, or `None` when finished.
    ///
    /// On each call we snapshot the current value, then either decrement it
    /// or set it to `None` (when we've just yielded 0).
    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current?; // returns None if already exhausted
        if value == 0 {
            self.current = None; // next call will return None
        } else {
            self.current = Some(value - 1);
        }
        Some(value)
    }

    /// We can provide an exact size hint because the remaining count is known.
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = match self.current {
            Some(v) => (v as usize) + 1,
            None => 0,
        };
        (remaining, Some(remaining))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_from_five() {
        let values: Vec<u32> = Countdown::new(5).collect();
        assert_eq!(values, vec![5, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn countdown_from_zero_yields_single_element() {
        let values: Vec<u32> = Countdown::new(0).collect();
        assert_eq!(values, vec![0]);
    }

    #[test]
    fn exhausted_iterator_returns_none() {
        let mut countdown = Countdown::new(1);
        assert_eq!(countdown.next(), Some(1));
        assert_eq!(countdown.next(), Some(0));
        assert_eq!(countdown.next(), None);
        // Fused behavior: stays None after exhaustion
        assert_eq!(countdown.next(), None);
    }

    #[test]
    fn size_hint_is_accurate() {
        let mut countdown = Countdown::new(3);
        assert_eq!(countdown.size_hint(), (4, Some(4))); // 3, 2, 1, 0
        countdown.next();
        assert_eq!(countdown.size_hint(), (3, Some(3))); // 2, 1, 0
        countdown.next();
        assert_eq!(countdown.size_hint(), (2, Some(2))); // 1, 0
        countdown.next();
        assert_eq!(countdown.size_hint(), (1, Some(1))); // 0
        countdown.next();
        assert_eq!(countdown.size_hint(), (0, Some(0))); // exhausted
    }

    #[test]
    fn works_with_iterator_adapters() {
        // Compose with standard adapters like map and filter
        let even_doubled: Vec<u32> = Countdown::new(6)
            .filter(|x| x % 2 == 0)
            .map(|x| x * 2)
            .collect();
        assert_eq!(even_doubled, vec![12, 8, 4, 0]);
    }

    #[test]
    fn sum_of_countdown() {
        let total: u32 = Countdown::new(4).sum();
        // 4 + 3 + 2 + 1 + 0 = 10
        assert_eq!(total, 10);
    }

    #[test]
    fn works_with_take() {
        let first_three: Vec<u32> = Countdown::new(10).take(3).collect();
        assert_eq!(first_three, vec![10, 9, 8]);
    }

    #[test]
    fn works_with_for_loop() {
        let mut seen = Vec::new();
        for value in Countdown::new(2) {
            seen.push(value);
        }
        assert_eq!(seen, vec![2, 1, 0]);
    }
}
