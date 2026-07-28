# Implementation Plan

## Examples

### Example 1: hello_greet
Demonstrates defining and exporting a typed greeting function in TypeScript.

Steps:
- [x] Create `examples/hello_greet/` directory structure
- [x] Create `examples/hello_greet/package.json` with Vitest dependency
- [x] Create `examples/hello_greet/tsconfig.json`
- [x] Create `examples/hello_greet/src/hello_greet.ts` with `greet` function
- [x] Create `examples/hello_greet/src/hello_greet.test.ts` with unit tests
- [x] Verify `tsc --noEmit -p .` passes
- [x] Verify `npm test --workspace hello_greet` passes

### Example 2: hello_greet_test
Demonstrates unit testing a TypeScript function with Vitest describe/it/expect.

Steps:
- [x] Create `examples/hello_greet_test/` directory structure
- [x] Create `examples/hello_greet_test/package.json` with Vitest dependency
- [x] Create `examples/hello_greet_test/tsconfig.json`
- [x] Create `examples/hello_greet_test/src/hello_greet.ts` (reusable greet function)
- [x] Create `examples/hello_greet_test/src/hello_greet.test.ts` with describe/it/expect pattern
- [x] Verify `tsc --noEmit -p .` passes
- [x] Verify `npm test --workspace hello_greet_test` passes

## Final Steps
- [x] Run full workspace build from root
- [x] Run full workspace tests from root
- [x] Create `.done` file

## Learnings

- **`moduleResolution: "bundler"`** is the right choice for ESM TypeScript packages
  used with Vitest (avoids the classic `Cannot find module` error that occurs with
  `"node16"` when `.js` extensions are not explicitly written in imports).
- **`"type": "module"`** in `package.json` is required so Node and Vitest treat
  `.ts` files as ES modules; without it Vitest falls back to CommonJS mode and
  `import.meta.url` would not be available.
- **`.js` extension in test imports** (`import { greet } from "./hello_greet.js"`)
  is the ESM convention even though the source file is `.ts`; TypeScript resolves
  it correctly and Vitest's transform layer handles it at runtime.
- **Vitest 1.x** bundles everything needed for TypeScript ESM projects out of the
  box — no separate `ts-node` or `@vitest/browser` config required for these
  simple examples.
