# Implementation Plan

## Examples

### Example 1: hello_greeting
Demonstrates defining a `greet` function that returns a greeting string, with a Vitest unit test.

Steps:
- [x] Create `examples/hello_greeting/` directory structure
- [x] Create `examples/hello_greeting/package.json` with Vitest dependency
- [x] Create `examples/hello_greeting/src/hello_greeting.js` with the `greet` function
- [x] Create `examples/hello_greeting/src/hello_greeting.test.js` with Vitest unit tests
- [x] Run `npm install --workspace hello_greeting` to install dependencies
- [x] Run `npm test --workspace hello_greeting` to verify tests pass
- [x] Run full workspace build and test from root
- [x] Create `.done` file upon success

## Learnings

- The package must use `"type": "module"` in `package.json` so ES module syntax
  (`import`/`export`) works natively with Node.js; without it, `import` statements
  cause a syntax error at runtime.
- Vitest `run` mode (non-watch) is triggered via `vitest run` in the test script,
  which is correct for CI-style one-shot test execution.
- Vitest 1.x resolves test files relative to the package root automatically —
  no extra `vitest.config.js` was needed for this simple case.
- The workspace `npm test --workspaces` command correctly delegates to each
  package's own `test` script in turn.
