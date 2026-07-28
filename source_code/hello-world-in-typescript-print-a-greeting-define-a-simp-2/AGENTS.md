# Implementation Plan

## Examples

### Example 1: hello_greet
Demonstrates defining and exporting a typed greeting function, plus calling it from an entry point.

- [x] Create `examples/hello_greet/` directory structure
- [x] Write `src/hello_greet.ts` with typed `greet` function
- [x] Write `src/index.ts` entry point that calls `greet` and logs the result
- [x] Write `src/hello_greet.test.ts` with Vitest unit tests
- [x] Write `package.json` with vitest dependency and test script
- [x] Write `tsconfig.json` for TypeScript compilation
- [x] Run `tsc --noEmit -p .` and confirm it passes
- [x] Run `npm test --workspace hello_greet` and confirm it passes

### Example 2: hello_greet_test
Demonstrates writing a Vitest unit test for the greet function.

- [x] Create `examples/hello_greet_test/` directory structure
- [x] Write `src/hello_greet_test.ts` with the greet function and its Vitest tests in one file
- [x] Write `package.json` with vitest dependency and test script
- [x] Write `tsconfig.json` for TypeScript compilation
- [x] Write `vitest.config.ts` to include `*_test.ts` files in discovery
- [x] Run `tsc --noEmit -p .` and confirm it passes
- [x] Run `npm test --workspace hello_greet_test` and confirm it passes

### Final checks
- [x] Run full workspace build from root
- [x] Run full workspace test from root
- [x] Create `.done` file

## Learnings

- **`skipLibCheck: true` is required** when using Vitest + Vite in a project without
  `@types/node`. Vite's own `.d.ts` files reference Node built-in modules; without
  `skipLibCheck`, `tsc --noEmit` reports dozens of errors even though your own code
  is perfectly typed.

- **Vitest file-discovery pattern** — by default Vitest only finds files matching
  `**/*.{test,spec}.?(c|m)[jt]s?(x)`. A file named `hello_greet_test.ts` (underscore
  suffix) is NOT picked up automatically. The fix is a `vitest.config.ts` that extends
  the `test.include` array with `src/**/*_test.ts`.

- **`--include` is not a valid Vitest CLI flag** (v1.x). Include-pattern overrides must
  go in `vitest.config.ts` (or `vitest.config.js`), not on the command line.

- **`moduleResolution: "bundler"`** works well for Vitest projects because Vitest uses
  Vite under the hood and handles module resolution the same way bundlers do.
