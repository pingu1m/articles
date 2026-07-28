# Implementation Plan

## Examples

### Example 1: hello_greet

**Goal**: Demonstrate defining a typed function with a default parameter, exporting it, and calling it to print a greeting.

**Steps**:
- [x] Create `examples/hello_greet/` directory structure
- [x] Create `examples/hello_greet/package.json` with Vitest and TypeScript dependencies
- [x] Create `examples/hello_greet/tsconfig.json` for TypeScript configuration
- [x] Create `examples/hello_greet/src/hello_greet.ts` with the `greet` function
- [x] Create `examples/hello_greet/src/hello_greet.test.ts` with Vitest unit tests
- [x] Install dependencies (`npm install` from workspace root)
- [x] Verify build passes: `tsc --noEmit -p .` inside the package
- [x] Verify tests pass: `npm test --workspace hello_greet`

## Learnings

- **`@types/node` is required** even for simple Node.js globals like `process`. Without it, `tsc --noEmit` fails with "Cannot find name 'process'" errors. Always add it to `devDependencies` alongside TypeScript.
- **`tsconfig.json` `"types": ["node"]`** must be set explicitly when using `module: NodeNext` to ensure Node.js built-in type definitions are picked up.
- **Vitest works seamlessly with `"type": "module"`** (ESM) packages — no extra config needed beyond adding it as a dev dependency.
- **Import `.js` extension in test files** when `moduleResolution` is `NodeNext`; TypeScript resolves `.ts` at compile time but Node/Vitest expects `.js` extensions in ESM imports (`import { greet } from "./hello_greet.js"`).
