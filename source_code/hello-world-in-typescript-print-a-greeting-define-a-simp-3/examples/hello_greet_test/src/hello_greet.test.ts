/**
 * hello_greet.test.ts
 *
 * Demonstrates unit testing a TypeScript function with Vitest.
 *
 * Key Vitest concepts shown here:
 *  - `describe`  – groups related tests under a named suite.
 *  - `it`        – defines a single test case (alias for `test`).
 *  - `expect`    – creates an assertion chain.
 *  - `.toBe`     – strict equality matcher (uses `Object.is` under the hood).
 *
 * Run with:  npm test --workspace hello_greet_test
 */

import { describe, it, expect } from "vitest";
import { greet } from "./hello_greet.js";

// `describe` creates a logical group of tests for the `greet` function.
describe("greet", () => {
  // Each `it` block is one isolated test case with a human-readable label.
  it('returns "Hello, World!" when called with "World"', () => {
    // `expect(value).toBe(expected)` performs a strict equality check.
    expect(greet("World")).toBe("Hello, World!");
  });

  it('returns "Hello, TypeScript!" when called with "TypeScript"', () => {
    expect(greet("TypeScript")).toBe("Hello, TypeScript!");
  });
});
