// greet_function.js
// Demonstrates defining a reusable, pure greeting function using
// modern ES module syntax (import/export).

/**
 * greet — builds a personalised greeting string.
 *
 * The function is *pure*: given the same name it always returns the
 * same string and has no side-effects.  The caller decides whether
 * to print, store, or do anything else with the result.
 *
 * @param {string} [name="World"] - The name to greet.
 *        Defaults to "World" when called with no arguments.
 * @returns {string} A greeting message, e.g. "Hello, Alice!"
 */
export function greet(name = "World") {
  return `Hello, ${name}!`;
}

// "Main guard" for ES modules: import.meta.url matches the process
// entry-point URL only when the file is run directly with Node.js
// (`node src/greet_function.js`), not when it is imported by a test.
if (import.meta.url === `file://${process.argv[1]}`) {
  // Print the default greeting and a personalised one to demonstrate both.
  console.log(greet());
  console.log(greet("JavaScript"));
}
