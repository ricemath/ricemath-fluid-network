"""Verify the Python boundary against native Rust bit references."""
import inspect

import ricemath_fluid_network as fluid


def test_public_surface() -> None:
    """Given the package, its required functions have Rust parameter names."""
    assert tuple(inspect.signature(fluid.emitter_flow).parameters) == (
        "coefficient", "exponent", "pressure"
    )
