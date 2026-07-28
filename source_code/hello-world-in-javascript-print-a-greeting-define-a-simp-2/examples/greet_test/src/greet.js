// greet.js
// The function under test for the greet_test example.
// A minimal, pure greeting helper — identical in spirit to the one
// in greet_function so readers can see the same pattern in isolation.

/**
 * greet — returns a greeting string for the given name.
 *
 * @param {string} [name="World"] - Name to include in the greeting.
 * @returns {string} e.g. "Hello, World!" or "Hello, Alice!"
 */
export function greet(name = "World") {
  return `Hello, ${name}!`;
}
