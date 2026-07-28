"""
Tests for the hello_greeting module.

Run with:
    uv run --package hello-greeting pytest -q
"""

from hello_greeting import greet


def test_greet_world() -> None:
    """greet('World') should return the classic 'Hello, World!' string."""
    assert greet("World") == "Hello, World!"


def test_greet_name() -> None:
    """greet should work with any name, not just 'World'."""
    assert greet("Alice") == "Hello, Alice!"


def test_greet_includes_name() -> None:
    """The returned string must contain the name that was passed in."""
    name = "Python"
    result = greet(name)
    assert name in result


def test_greet_format() -> None:
    """The returned string must follow the 'Hello, <name>!' format exactly."""
    assert greet("Bob") == "Hello, Bob!"
    # Verify it starts with 'Hello, ' and ends with '!'
    result = greet("Bob")
    assert result.startswith("Hello, ")
    assert result.endswith("!")
