/**
 * hello_greet.ts
 *
 * Defines and exports a simple typed greeting function.
 * The function accepts a name string and returns a formatted greeting.
 */

/**
 * Returns a greeting string for the given name.
 *
 * @param name - The name to greet.
 * @returns A string of the form "Hello, <name>!"
 */
export function greet(name: string): string {
  return `Hello, ${name}!`;
}
