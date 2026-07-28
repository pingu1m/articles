/**
 * hello_greeting.js
 *
 * Demonstrates how to define a simple reusable function in JavaScript.
 *
 * Key concepts:
 *  - Default function parameters: if no argument is passed, the parameter
 *    falls back to the specified default value ('World' in this case).
 *  - Template literals: backtick strings that allow embedded expressions
 *    via ${...} syntax, making string construction clean and readable.
 *  - ES module exports: the `export` keyword makes the function available
 *    to other modules that import this file.
 */

/**
 * Returns a personalised greeting string.
 *
 * @param {string} [name='World'] - The name to greet. Defaults to 'World'.
 * @returns {string} A greeting in the form "Hello, <name>!"
 *
 * @example
 * greet();          // → 'Hello, World!'
 * greet('Alice');   // → 'Hello, Alice!'
 */
export function greet(name = 'World') {
  return `Hello, ${name}!`;
}
