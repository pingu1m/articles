/**
 * hello_greet_test.ts
 *
 * This file serves two purposes:
 *   1. Defines the typed `greet` function (the subject under test).
 *   2. Contains the Vitest unit tests that verify the function's behaviour.
 *
 * Having both in one file makes the test-writing pattern easy to follow —
 * in a real project you would typically separate them into distinct files.
 *
 * Run the tests with: npm test
 */

import { describe, it, expect } from "vitest";

// ─── Implementation ──────────────────────────────────────────────────────────

/**
 * Returns a greeting string for the given name.
 *
 * @param name - The name to greet.
 * @returns A string of the form "Hello, <name>!"
 */
export function greet(name: string): string {
  return `Hello, ${name}!`;
}

// ─── Tests ───────────────────────────────────────────────────────────────────

describe("greet", () => {
  it("greets 'World' correctly", () => {
    expect(greet("World")).toBe("Hello, World!");
  });

  it("greets 'TypeScript' correctly", () => {
    expect(greet("TypeScript")).toBe("Hello, TypeScript!");
  });
});
