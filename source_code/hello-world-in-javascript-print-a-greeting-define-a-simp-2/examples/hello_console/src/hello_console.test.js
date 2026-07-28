// hello_console.test.js
// Unit tests for hello_console.js using Vitest.
//
// Two things are verified:
//   1. The function RETURNS the expected greeting string.
//   2. The function CALLS console.log with that same string
//      (confirmed via a spy so we don't pollute test output).

import { describe, it, expect, vi, afterEach } from "vitest";

// CommonJS require works fine in a Vitest project that has no
// "type": "module" in package.json (hello_console uses CJS exports).
const { printGreeting, greeting } = require("./hello_console.js");

describe("printGreeting", () => {
  afterEach(() => {
    // Restore any spies after each test so they don't bleed into others.
    vi.restoreAllMocks();
  });

  it("returns the greeting string", () => {
    // Spy *before* calling so we can silence the log in tests.
    vi.spyOn(console, "log").mockImplementation(() => {});

    const result = printGreeting();

    expect(result).toBe("Hello, World!");
  });

  it("calls console.log with the greeting string", () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});

    printGreeting();

    // The spy must have been called exactly once with the right text.
    expect(logSpy).toHaveBeenCalledOnce();
    expect(logSpy).toHaveBeenCalledWith(greeting);
  });

  it("exported greeting constant has the correct value", () => {
    expect(greeting).toBe("Hello, World!");
  });
});
