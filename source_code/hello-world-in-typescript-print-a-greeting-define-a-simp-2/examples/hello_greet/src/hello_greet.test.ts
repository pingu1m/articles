/**
 * hello_greet.test.ts
 *
 * Vitest unit tests for the greet function defined in hello_greet.ts.
 * Run with: npm test
 */

import { describe, it, expect } from "vitest";
import { greet } from "./hello_greet";

describe("greet", () => {
  it("returns a greeting for 'World'", () => {
    // The most classic greeting
    expect(greet("World")).toBe("Hello, World!");
  });

  it("returns a greeting for 'TypeScript'", () => {
    // Works for any name, not just 'World'
    expect(greet("TypeScript")).toBe("Hello, TypeScript!");
  });
});
