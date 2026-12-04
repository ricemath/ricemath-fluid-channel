"""Given the package, when imported, then its public API is present."""


def test_import() -> None:
    """Given Python bindings, when imported, then expose the requested functions."""
    import ricemath_fluid_channel as channel

    assert callable(channel.flow_area)
