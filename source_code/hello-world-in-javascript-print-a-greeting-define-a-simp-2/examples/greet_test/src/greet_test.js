// greet_test.js
// Demonstrates how to write a Vitest unit test from scratch.
//
// Key concepts shown:
//   • import a function from a local module
//   • describe() — groups related tests under a named suite
//   • it() / test() — defines a single test case
//   • expect().toBe() — strict equality assertion
//
// Run this file with:  npm test  (inside the greet_test workspace)

import { describe, it, expect } from "vitest";

// Import the function we want to verify.
import { greet } from "./greet.js";

// describe() creates a labelled test suite.  All `it` blocks inside
// belong to this suite and share the same subject: the greet function.
describe("greet", () => {
  // Test case 1 — default behaviour (no argument supplied).
  it('returns "Hello, World!" when called without arguments', () => {
    // expect(actual).toBe(expected) uses Object.is for strict equality.
    expect(greet()).toBe("Hello, World!");
  });

  // Test case 2 — custom name argument.
  it("returns a greeting that includes the provided name", () => {
    expect(greet("JavaScript")).toBe("Hello, JavaScript!");
  });
});
