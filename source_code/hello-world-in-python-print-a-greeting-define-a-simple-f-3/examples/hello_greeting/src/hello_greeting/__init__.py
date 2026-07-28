"""
hello_greeting — a minimal "Hello, World!" example in Python.

This module shows how to:
  1. Define a function with type hints.
  2. Return a formatted greeting string.
  3. Run the function as a standalone script via the __main__ guard.
"""


def greet(name: str) -> str:
    """Return a personalised greeting for *name*.

    Args:
        name: The name of the person (or thing) to greet.

    Returns:
        A greeting string in the form ``"Hello, <name>!"``.

    Example::

        >>> greet("World")
        'Hello, World!'
    """
    return f"Hello, {name}!"


# ---------------------------------------------------------------------------
# Script entry-point
# ---------------------------------------------------------------------------
# When this file is executed directly (``python -m hello_greeting`` or
# ``python __init__.py``), Python sets __name__ to "__main__".  The guard
# below ensures this block is *only* run when the file is executed as a
# script — not when it is imported as a module by other code or by the test
# suite.
if __name__ == "__main__":
    print(greet("World"))
