/**
 * hello_greeting.test.js
 *
 * Unit tests for the greet() function using Vitest.
 *
 * Vitest mirrors the Jest API, so the describe / it / expect pattern
 * should feel familiar if you've used Jest before.
 */

import { describe, it, expect } from 'vitest';
import { greet } from './hello_greeting.js';

describe('greet()', () => {
  it('returns "Hello, World!" when called with no arguments', () => {
    // The default parameter kicks in when no name is supplied.
    expect(greet()).toBe('Hello, World!');
  });

  it('returns a personalised greeting when a name is provided', () => {
    // A custom name replaces the default, producing a tailored message.
    expect(greet('Alice')).toBe('Hello, Alice!');
  });
});
