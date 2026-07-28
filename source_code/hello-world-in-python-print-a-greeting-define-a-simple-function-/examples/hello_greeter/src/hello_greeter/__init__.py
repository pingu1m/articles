"""hello_greeter – a minimal greeting module.

This module shows three foundational Python ideas:
  1. Defining a function with a **default parameter**.
  2. Using **type hints** and an **f-string** for readable output.
  3. The ``if __name__ == "__main__"`` guard so the module can be both
     imported *and* run directly from the command line.
"""


def greet(name: str = "World") -> str:
    """Return a personalised greeting string.

    Parameters
    ----------
    name:
        The name to greet.  Defaults to ``"World"`` so that calling
        ``greet()`` with no arguments yields the classic "Hello, World!".

    Returns
    -------
    str
        A greeting of the form ``"Hello, <name>!"``.

    Examples
    --------
    >>> greet()
    'Hello, World!'
    >>> greet("Alice")
    'Hello, Alice!'
    """
    return f"Hello, {name}!"


# ---------------------------------------------------------------------------
# Script entry-point
# ---------------------------------------------------------------------------
# When this file is executed directly (``python -m hello_greeter`` or
# ``python __init__.py``), Python sets ``__name__`` to ``"__main__"``.
# Wrapping the script logic in this guard prevents it from running when the
# module is *imported* by another file or by the test suite.
if __name__ == "__main__":
    print(greet())          # Hello, World!
    print(greet("Alice"))   # Hello, Alice!
