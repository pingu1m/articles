"""hello_world — a minimal greeting module.

This module shows how to:
* Define a function with a *default parameter*.
* Return a formatted string using an f-string.
* Guard top-level code with the ``if __name__ == "__main__"`` pattern.
"""


def greet(name: str = "World") -> str:
    """Return a personalised greeting.

    Parameters
    ----------
    name:
        The name to greet.  Defaults to ``"World"`` so that calling
        ``greet()`` with no arguments produces the classic message.

    Returns
    -------
    str
        A string of the form ``"Hello, <name>!"``.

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
if __name__ == "__main__":
    # When the file is executed directly (python -m hello_world), print the
    # default greeting so users get instant feedback.
    print(greet())
