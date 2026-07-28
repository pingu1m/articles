// greet_function.test.js
// Unit tests for greet_function.js using Vitest.
//
// Because greet() is a pure function — no side-effects, no I/O —
// the tests simply call it and inspect the returned string.

import { describe, it, expect } from "vitest";
import { greet } from "./greet_function.js";

describe("greet", () => {
  it('returns "Hello, World!" when called with no arguments (default parameter)', () => {
    expect(greet()).toBe("Hello, World!");
  });

  it("returns a personalised greeting when a name is supplied", () => {
    expect(greet("Alice")).toBe("Hello, Alice!");
  });

  it("handles any string name, including numbers-as-strings", () => {
    expect(greet("42")).toBe("Hello, 42!");
  });
});
