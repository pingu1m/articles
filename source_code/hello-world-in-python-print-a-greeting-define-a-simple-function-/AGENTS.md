# Implementation Plan

## Examples

### 1. `hello_greeter`
Demonstrates defining a greeting function with a default parameter and an `if __name__ == "__main__"` guard.

#### Steps
- [x] Create `examples/hello_greeter/` directory structure
- [x] Create `examples/hello_greeter/pyproject.toml`
- [x] Create `examples/hello_greeter/src/hello_greeter/__init__.py` with `greet()` function
- [x] Create `examples/hello_greeter/tests/test_hello_greeter.py` with two test cases
- [x] Run `uv sync --package hello_greeter` and verify it succeeds
- [x] Run `uv run --package hello_greeter pytest -q` and verify all tests pass

## Learnings

- `uv run pytest -q` from the workspace root fails with `ModuleNotFoundError` because the root
  package does not list individual workspace members as dependencies. The correct per-example
  test command is `uv run --package hello_greeter pytest -q`, which resolves and installs the
  member package before running its tests.
- `dependency-groups` (PEP 735) with `dev = ["pytest>=8.0"]` is the idiomatic way to declare
  dev-only deps in a uv workspace member — no `[project.optional-dependencies]` needed.
