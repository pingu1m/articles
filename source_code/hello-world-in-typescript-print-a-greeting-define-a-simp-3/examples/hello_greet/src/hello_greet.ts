/**
 * hello_greet.ts
 *
 * Demonstrates how to define and export a typed function in TypeScript.
 * The `greet` function accepts a `name` parameter typed as `string` and
 * returns a greeting string, making the contract explicit for callers.
 */

/**
 * Returns a personalised greeting for the given name.
 *
 * @param name - The name of the person (or thing) to greet.
 * @returns A greeting string, e.g. "Hello, World!".
 */
export function greet(name: string): string {
  return `Hello, ${name}!`;
}

// Main block: runs only when the file is executed directly.
// Using `import.meta.url` is the ESM-idiomatic way to detect the entry point.
const isMain =
  typeof process !== "undefined" &&
  process.argv[1] === new URL(import.meta.url).pathname;

if (isMain) {
  console.log(greet("World")); // → Hello, World!
}
