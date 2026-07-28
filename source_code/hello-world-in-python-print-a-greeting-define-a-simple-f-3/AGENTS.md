# AGENTS.md — Implementation Plan

## Examples

### Example 1: hello_greeting

**Purpose**: Demonstrates defining a greeting function, running it as a script, and testing it with pytest.

**Steps**:
- [x] Create directory structure: `examples/hello_greeting/src/hello_greeting/`
- [x] Create `examples/hello_greeting/pyproject.toml` with package metadata and pytest dependency
- [x] Create `examples/hello_greeting/src/hello_greeting/__init__.py` with `greet()` function, type hints, and `__main__` guard
- [x] Create `examples/hello_greeting/tests/test_hello_greeting.py` with pytest unit tests
- [x] Run `uv sync --package hello-greeting` and verify it succeeds
- [x] Run `uv run --package hello-greeting pytest -q` and verify all tests pass

---

## Completion Checklist

- [x] All examples build successfully with `uv sync --package {name}`
- [x] All examples pass `uv run --package {name} pytest -q`
- [x] Full workspace build and test from root passes
- [x] `.done` file created at workspace root

---

## Learnings

- **pytest as regular dependency**: Placing `pytest` under `[project.optional-dependencies]` (i.e. as a dev extra) means `uv sync --package hello-greeting` does NOT install it, because uv sync installs the package's default dependencies only. Moving `pytest` to `dependencies = [...]` ensures it is always present in the venv, which is fine for a code-examples package where tests are integral to the content.

- **Root workspace must depend on member packages**: When running `uv sync` from the workspace root, uv only installs packages that the root project (or its transitive deps) actually declares as dependencies. If the root's `dependencies` list is empty, member packages get uninstalled on a root-level sync. Adding each member as a workspace dependency (`hello-greeting = { workspace = true }`) under `[tool.uv.sources]` keeps them installed.

- **Ambient Python / pytest conflict**: The shell had `VIRTUAL_ENV` pointing to another venv (`tech-writer`), which surfaced a Python 3.12 pytest with extra plugins (langsmith, logfire, anyio). Once pytest was installed in the project's own `.venv` (Python 3.13), `uv run` correctly used the project venv and all tests passed.
