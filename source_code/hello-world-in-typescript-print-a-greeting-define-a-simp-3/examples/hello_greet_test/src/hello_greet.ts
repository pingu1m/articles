/**
 * hello_greet.ts
 *
 * A simple, typed greeting function used by the hello_greet_test example to
 * demonstrate how Vitest's describe / it / expect API works in practice.
 */

/**
 * Returns a personalised greeting for the given name.
 *
 * @param name - The name to include in the greeting.
 * @returns A greeting string of the form "Hello, <name>!".
 */
export function greet(name: string): string {
  return `Hello, ${name}!`;
}
