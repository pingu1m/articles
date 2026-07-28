/**
 * hello_greet.ts
 *
 * Demonstrates how to define a typed function in TypeScript with a default
 * parameter, export it as a module, and call it to print a greeting.
 *
 * Key concepts:
 *  - Function type annotations (parameter type and return type)
 *  - Default parameter values
 *  - Named exports
 */

/**
 * Returns a greeting string for the given name.
 *
 * @param name - The name to greet. Defaults to "World".
 * @returns     A greeting of the form "Hello, <name>!".
 *
 * @example
 * greet();            // "Hello, World!"
 * greet("TypeScript"); // "Hello, TypeScript!"
 */
export function greet(name: string = "World"): string {
  return `Hello, ${name}!`;
}

// ---------------------------------------------------------------------------
// Main entry point — only runs when the file is executed directly.
// ---------------------------------------------------------------------------

// When the module is the entry point Node resolves it by its own URL, so we
// can use `import.meta.url` to detect "am I the main script?".
const isMain =
  typeof process !== "undefined" &&
  process.argv[1] !== undefined &&
  new URL(import.meta.url).pathname === process.argv[1];

if (isMain) {
  // Call greet with no argument to use the default parameter.
  console.log(greet());            // Hello, World!

  // Call greet with an explicit name.
  console.log(greet("TypeScript")); // Hello, TypeScript!
}
