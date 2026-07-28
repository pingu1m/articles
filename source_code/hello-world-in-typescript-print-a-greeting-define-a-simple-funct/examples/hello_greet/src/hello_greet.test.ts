/**
 * hello_greet.test.ts
 *
 * Unit tests for the `greet` function defined in hello_greet.ts.
 *
 * Uses Vitest — a fast, Vite-native test runner that is a drop-in
 * replacement for Jest in modern TypeScript projects.
 */

import { describe, it, expect } from "vitest";
import { greet } from "./hello_greet.js";

describe("greet", () => {
  it('returns "Hello, World!" when called with no arguments', () => {
    // The default parameter should produce the classic "Hello, World!" greeting.
    expect(greet()).toBe("Hello, World!");
  });

  it('returns "Hello, TypeScript!" when called with "TypeScript"', () => {
    // Passing an explicit name should replace the default.
    expect(greet("TypeScript")).toBe("Hello, TypeScript!");
  });

  it("returns a greeting for any arbitrary name", () => {
    // The function should work with any string value.
    expect(greet("Alice")).toBe("Hello, Alice!");
    expect(greet("Bob")).toBe("Hello, Bob!");
  });

  it("includes the provided name in the returned string", () => {
    const name = "Claude";
    const result = greet(name);
    // The result must contain the name we passed in.
    expect(result).toContain(name);
  });

  it("returns a string type", () => {
    // TypeScript enforces this at compile time, but it's good practice to
    // confirm the runtime type as well.
    expect(typeof greet()).toBe("string");
  });
});
