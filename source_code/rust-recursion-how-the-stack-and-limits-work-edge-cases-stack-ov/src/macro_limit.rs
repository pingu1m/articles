/// Demonstrates the compile-time `recursion_limit` attribute.
///
/// `#![recursion_limit = "..."]` controls how deeply the compiler will expand
/// macros and resolve traits — it has **nothing** to do with runtime recursion.
///
/// The macro below uses "tt-munching": it peels off one token at a time and
/// recurses on the rest. Each peeled token adds one level of macro expansion.
/// With 150 tokens the expansion depth exceeds the default limit of 128,
/// so we need `#![recursion_limit = "256"]` (set in lib.rs).
macro_rules! count_tokens {
    () => { 0u64 };
    ($_head:tt $($tail:tt)*) => {
        1u64 + count_tokens!($($tail)*)
    };
}

/// Expands `count_tokens!` with 150 token-trees.
/// Requires `recursion_limit >= 150`; the default of 128 would reject this.
pub fn macro_generated_value() -> u64 {
    count_tokens!(
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
        . . . . . . . . . .
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_expands_to_150() {
        assert_eq!(macro_generated_value(), 150);
    }
}
