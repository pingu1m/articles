"""Tests for the hello_world.greet function."""

from hello_world import greet


def test_greet_default() -> None:
    """Calling greet() with no arguments should return 'Hello, World!'."""
    assert greet() == "Hello, World!"


def test_greet_custom_name() -> None:
    """Calling greet('Alice') should return 'Hello, Alice!'."""
    assert greet("Alice") == "Hello, Alice!"
