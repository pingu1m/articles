/**
 * hello_world.js
 *
 * Demonstrates how to:
 *  1. Define a reusable greeting function in JavaScript.
 *  2. Export that function so it can be imported by other modules and tests.
 *  3. Print a greeting to the console when the module is run directly.
 */

/**
 * Returns a personalised greeting string.
 *
 * @param {string} name - The name of the person (or thing) to greet.
 * @returns {string} A greeting in the form "Hello, <name>!".
 *
 * @example
 * greet('World');       // → "Hello, World!"
 * greet('JavaScript'); // → "Hello, JavaScript!"
 */
export function greet(name) {
  return `Hello, ${name}!`;
}

// When this file is executed directly (e.g. `node src/hello_world.js`),
// print a greeting to the console.  This block is intentionally *not* run
// when the module is imported, so it never interferes with tests.
console.log(greet('World'));
