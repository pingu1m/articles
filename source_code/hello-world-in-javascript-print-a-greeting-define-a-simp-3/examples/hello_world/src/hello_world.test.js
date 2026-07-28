/**
 * hello_world.test.js
 *
 * Unit tests for the greet() function using Vitest.
 *
 * Run with:  npm test --workspace hello_world
 */

import { describe, it, expect } from 'vitest';
import { greet } from './hello_world.js';

describe('greet', () => {
  it('returns "Hello, World!" when called with "World"', () => {
    expect(greet('World')).toBe('Hello, World!');
  });

  it('returns "Hello, JavaScript!" when called with "JavaScript"', () => {
    expect(greet('JavaScript')).toBe('Hello, JavaScript!');
  });

  it('includes the provided name in the greeting', () => {
    const name = 'Alice';
    expect(greet(name)).toContain(name);
  });

  it('always starts with "Hello, "', () => {
    expect(greet('Bob')).toMatch(/^Hello, /);
  });

  it('always ends with "!"', () => {
    expect(greet('Charlie')).toMatch(/!$/);
  });
});
