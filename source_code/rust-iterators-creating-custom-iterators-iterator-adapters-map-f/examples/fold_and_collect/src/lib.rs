use std::collections::HashMap;

/// Counts word frequencies in a slice of strings using `fold`.
///
/// `fold` carries an accumulator through every element, giving you full
/// control over how results are combined. Building a frequency map is
/// a textbook use-case: the accumulator is a `HashMap` and each step
/// increments the count for the current word.
pub fn word_frequencies(words: &[&str]) -> HashMap<String, usize> {
    words.iter().fold(HashMap::new(), |mut acc, &word| {
        *acc.entry(word.to_lowercase()).or_insert(0) += 1;
        acc
    })
}

/// Joins words with a separator using `fold`, showing how fold can
/// replace a dedicated `join` when you need custom logic.
pub fn join_words(words: &[&str], sep: &str) -> String {
    words
        .iter()
        .enumerate()
        .fold(String::new(), |mut acc, (i, &word)| {
            if i > 0 {
                acc.push_str(sep);
            }
            acc.push_str(word);
            acc
        })
}

/// Demonstrates `collect` with turbofish syntax to drive type-directed
/// collection into different container types from the same iterator.
pub fn collect_into_vec(n: usize) -> Vec<i32> {
    // The turbofish `::<Vec<i32>>` tells the compiler which `FromIterator`
    // impl to use — no type annotation on the binding needed.
    (0..n as i32).collect::<Vec<i32>>()
}

/// Collects an iterator of `(key, value)` pairs directly into a `HashMap`.
pub fn collect_into_map(pairs: &[(&str, i32)]) -> HashMap<String, i32> {
    pairs
        .iter()
        .map(|&(k, v)| (k.to_string(), v))
        .collect::<HashMap<String, i32>>()
}

/// Partitions numbers into (evens, odds) using `partition`, which is a
/// specialised form of collect that splits into two collections.
pub fn partition_even_odd(nums: &[i32]) -> (Vec<i32>, Vec<i32>) {
    nums.iter().copied().partition(|&n| n % 2 == 0)
}

/// Collects an iterator of `Result`s, short-circuiting on the first error.
/// This is one of the most useful `collect` patterns in real-world Rust:
/// `Iterator<Item = Result<T, E>> -> Result<Vec<T>, E>`.
pub fn parse_all(inputs: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    inputs.iter().map(|s| s.parse::<i32>()).collect()
}

/// `sum` is syntactic sugar for `fold(0, |acc, x| acc + x)`.
pub fn sum_of(nums: &[i32]) -> i32 {
    nums.iter().copied().sum()
}

/// `product` is syntactic sugar for `fold(1, |acc, x| acc * x)`.
pub fn product_of(nums: &[i32]) -> i64 {
    nums.iter().map(|&n| n as i64).product()
}

/// Manual fold equivalent of `sum`, showing what the shorthand desugars to.
pub fn sum_via_fold(nums: &[i32]) -> i32 {
    nums.iter().fold(0, |acc, &x| acc + x)
}

/// Demonstrates `fold` for running‐maximum — a case where `sum`/`product`
/// shortcuts don't apply and you need the full power of fold.
pub fn running_max(nums: &[i32]) -> Option<i32> {
    nums.iter().copied().fold(None, |acc, x| match acc {
        None => Some(x),
        Some(prev) => Some(prev.max(x)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── fold tests ──────────────────────────────────────────────────

    #[test]
    fn test_word_frequencies_basic() {
        let words = vec!["rust", "is", "great", "rust", "is", "fast"];
        let freq = word_frequencies(&words);
        assert_eq!(freq["rust"], 2);
        assert_eq!(freq["is"], 2);
        assert_eq!(freq["great"], 1);
        assert_eq!(freq["fast"], 1);
    }

    #[test]
    fn test_word_frequencies_case_insensitive() {
        let words = vec!["Rust", "RUST", "rust"];
        let freq = word_frequencies(&words);
        assert_eq!(freq["rust"], 3);
        assert_eq!(freq.len(), 1);
    }

    #[test]
    fn test_word_frequencies_empty() {
        let freq = word_frequencies(&[]);
        assert!(freq.is_empty());
    }

    #[test]
    fn test_join_words() {
        assert_eq!(join_words(&["hello", "world"], ", "), "hello, world");
        assert_eq!(join_words(&["solo"], "-"), "solo");
        assert_eq!(join_words(&[], " "), "");
    }

    // ── collect tests ───────────────────────────────────────────────

    #[test]
    fn test_collect_into_vec() {
        assert_eq!(collect_into_vec(5), vec![0, 1, 2, 3, 4]);
        assert_eq!(collect_into_vec(0), Vec::<i32>::new());
    }

    #[test]
    fn test_collect_into_map() {
        let pairs = vec![("a", 1), ("b", 2)];
        let map = collect_into_map(&pairs);
        assert_eq!(map["a"], 1);
        assert_eq!(map["b"], 2);
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn test_partition_even_odd() {
        let nums = vec![1, 2, 3, 4, 5, 6];
        let (evens, odds) = partition_even_odd(&nums);
        assert_eq!(evens, vec![2, 4, 6]);
        assert_eq!(odds, vec![1, 3, 5]);
    }

    #[test]
    fn test_parse_all_success() {
        let inputs = vec!["1", "2", "3"];
        assert_eq!(parse_all(&inputs).unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn test_parse_all_failure() {
        let inputs = vec!["1", "nope", "3"];
        assert!(parse_all(&inputs).is_err());
    }

    // ── sum / product tests ─────────────────────────────────────────

    #[test]
    fn test_sum_of() {
        assert_eq!(sum_of(&[1, 2, 3, 4, 5]), 15);
        assert_eq!(sum_of(&[]), 0);
    }

    #[test]
    fn test_product_of() {
        assert_eq!(product_of(&[1, 2, 3, 4]), 24);
        assert_eq!(product_of(&[5, 0, 3]), 0);
    }

    #[test]
    fn test_sum_via_fold_matches_sum() {
        let nums = vec![10, 20, 30];
        assert_eq!(sum_of(&nums), sum_via_fold(&nums));
    }

    // ── running max (advanced fold) ─────────────────────────────────

    #[test]
    fn test_running_max() {
        assert_eq!(running_max(&[3, 1, 4, 1, 5, 9, 2, 6]), Some(9));
        assert_eq!(running_max(&[-5, -3, -8]), Some(-3));
        assert_eq!(running_max(&[]), None);
    }
}
