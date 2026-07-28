"""Tests for the hello_greeter module."""

from hello_greeter import greet


def test_greet_default_returns_hello_world():
    """Calling greet() with no arguments should return 'Hello, World!'."""
    assert greet() == "Hello, World!"


def test_greet_custom_name_returns_hello_alice():
    """Calling greet('Alice') should return 'Hello, Alice!'."""
    assert greet("Alice") == "Hello, Alice!"
