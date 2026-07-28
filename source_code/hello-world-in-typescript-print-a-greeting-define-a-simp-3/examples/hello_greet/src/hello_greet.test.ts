/**
 * hello_greet.test.ts
 *
 * Unit tests for the `greet` function using Vitest.
 * These tests verify that the function returns the expected string for
 * different inputs, demonstrating the basic Vitest `describe / it / expect`
 * pattern.
 */

import { describe, it, expect } from "vitest";
import { greet } from "./hello_greet.js";

describe("greet", () => {
  it('returns "Hello, World!" when called with "World"', () => {
    expect(greet("World")).toBe("Hello, World!");
  });

  it('returns "Hello, TypeScript!" when called with "TypeScript"', () => {
    expect(greet("TypeScript")).toBe("Hello, TypeScript!");
  });
});
