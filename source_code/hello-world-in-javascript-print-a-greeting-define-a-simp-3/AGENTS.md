# AGENTS.md — Implementation Plan

## Examples

### Example 1: hello_world
Demonstrates defining a greeting function, printing output, and unit testing with Vitest.

**Location**: `examples/hello_world/`

**Steps**:
- [x] Create `examples/hello_world/` directory structure
- [x] Create `examples/hello_world/package.json` with Vitest dependency
- [x] Create `examples/hello_world/src/hello_world.js` with `greet` function and `console.log` invocation
- [x] Create `examples/hello_world/src/hello_world.test.js` with Vitest describe/it/expect tests
- [x] Run `npm install --workspace hello_world` and verify success
- [x] Run `npm test --workspace hello_world` and verify all tests pass

---

## Completion Checklist
- [x] All examples pass `npm install --workspace {name}`
- [x] All examples pass `npm test --workspace {name}`
- [x] Full workspace build and test from root passes
- [x] `.done` file created

---

## Learnings

- Used `"type": "module"` in `package.json` to enable native ES module `import`/`export` syntax — required for both the source file and the Vitest tests.
- Vitest v2 picks up test files matching `*.test.js` automatically with no extra config needed; the default `vitest run` mode (non-watch) is ideal for CI and workspace scripts.
- The `console.log` call at the module's top level runs once when the module is first evaluated — even during tests. This is expected behaviour and doesn't affect test outcomes; Vitest captures/reports it under `stdout`.
- npm workspaces correctly resolves `--workspace hello_world` (by package name) even though the directory name uses an underscore.
