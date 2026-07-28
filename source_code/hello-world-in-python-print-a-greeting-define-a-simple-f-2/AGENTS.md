# Implementation Plan

## Examples

### Example 1: hello_world
Demonstrates defining a `greet` function with a default parameter, returning a
formatted string, and testing it with pytest.

Steps:
- [x] Create `examples/hello_world/` directory structure
- [x] Write `examples/hello_world/pyproject.toml`
- [x] Write `examples/hello_world/src/hello_world/__init__.py` with `greet` function
- [x] Write `examples/hello_world/tests/test_hello_world.py` with pytest tests
- [x] Run `uv sync --package hello_world` and confirm it succeeds
- [x] Run `uv run --package hello_world pytest -q` and confirm all tests pass

---

## Learnings

- **`dependency-groups` vs `[project.optional-dependencies]`**: uv automatically
  installs `[dependency-groups] dev` entries when syncing a workspace member;
  `[project.optional-dependencies]` extras are *not* auto-activated by
  `uv run --package`, so pytest would end up missing if declared that way.
- **Package name normalisation**: uv normalises the package name to
  `hello-world` (hyphens) in the lock file even when `pyproject.toml` uses
  `hello_world` (underscores). Both `--package hello_world` and
  `--package hello-world` work on the CLI.
