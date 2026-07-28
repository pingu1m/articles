// hello_console.js
// Demonstrates the most basic way to print output in JavaScript:
// using console.log with a pre-defined greeting string.

// A constant that holds our greeting message.
const greeting = "Hello, World!";

/**
 * printGreeting — logs the greeting to stdout and returns it.
 *
 * Returning the string makes the function unit-testable without
 * having to capture stdout; the console.log side-effect is still
 * present so running the file directly shows the message.
 *
 * @returns {string} The greeting that was printed.
 */
function printGreeting() {
  console.log(greeting);
  return greeting;
}

// "Main guard": only run when this file is executed directly
// (node src/hello_console.js), not when it is require()-d by a test.
if (require.main === module) {
  printGreeting();
}

// Export the function so tests can import it without triggering
// the main-guard block above.
module.exports = { printGreeting, greeting };
