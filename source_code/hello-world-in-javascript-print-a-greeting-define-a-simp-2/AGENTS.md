# Implementation Plan

## Examples

### Example 1: hello_console
Demonstrates: Using `console.log` to print a static greeting.

- [x] Create `examples/hello_console/` directory structure
- [x] Write `examples/hello_console/src/hello_console.js` — const greeting, console.log call, module.exports
- [x] Write `examples/hello_console/src/hello_console.test.js` — spy on console.log, assert return value
- [x] Write `examples/hello_console/package.json` with vitest dependency and test script
- [x] Run `npm install --workspace hello_console` and verify it passes
- [x] Run `npm test --workspace hello_console` and verify all tests pass

### Example 2: greet_function
Demonstrates: Defining and exporting a pure greeting function using ES module syntax.

- [x] Create `examples/greet_function/` directory structure
- [x] Write `examples/greet_function/src/greet_function.js` — function with template literal, default param, export, main guard
- [x] Write `examples/greet_function/src/greet_function.test.js` — tests for default and custom name
- [x] Write `examples/greet_function/package.json` with ESM (`"type": "module"`), vitest, and test script
- [x] Run `npm install --workspace greet_function` and verify it passes
- [x] Run `npm test --workspace greet_function` and verify all tests pass

### Example 3: greet_test
Demonstrates: Writing and running a Vitest unit test for a simple function.

- [x] Create `examples/greet_test/` directory structure
- [x] Write `examples/greet_test/src/greet.js` — the function under test (pure greet helper)
- [x] Write `examples/greet_test/src/greet_test.js` — describe block with two `it` assertions
- [x] Write `examples/greet_test/package.json` with ESM, vitest, and test script
- [x] Add `examples/greet_test/vitest.config.js` to include `*_test.js` pattern
- [x] Run `npm install --workspace greet_test` and verify it passes
- [x] Run `npm test --workspace greet_test` and verify all tests pass

## Full Workspace Validation

- [x] Run `npm install` from workspace root
- [x] Run `npm test --workspaces` from workspace root (all tests pass)
- [x] Create `.done` file

---

## Learnings

- **Vitest default include pattern**: Vitest only picks up files matching `**/*.{test,spec}.?(c|m)[jt]s?(x)` by default. When an example's source file IS the test file and is named with the `_test.js` suffix (e.g. `greet_test.js`), a `vitest.config.js` must extend the `include` glob to add `**/*_test.js`. Without this, `vitest run` exits with code 1 ("No test files found").

- **CJS vs ESM mixing in Vitest**: `hello_console` uses CommonJS (`module.exports`, `require.main`). Its test file can use ESM `import` syntax for Vitest helpers but must use `require()` to import the CJS module under test. This works without any extra config as long as there is no `"type": "module"` in the package.json.

- **ESM main guard**: For ES module files (`"type": "module"`), the CJS `require.main === module` pattern does not work. The equivalent ESM idiom is `import.meta.url === \`file://\${process.argv[1]}\``.

- **Workspace `npm test --workspaces`**: Runs every workspace's `test` script sequentially from the root. All three examples (8 tests total) pass cleanly.
