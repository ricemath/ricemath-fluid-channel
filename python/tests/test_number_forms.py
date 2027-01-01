"""Number dispatch preserves float bits and checks exact inputs before rounding."""

from fractions import Fraction

import pyrmathfluidchannel as channel
import pytest


def test_rounded_integer_rejects_loss() -> None:
    """Given an inexact integer, when rounded geometry runs, then it refuses the input."""
    with pytest.raises((ValueError, OverflowError)):
        channel.flow_area(channel.Section(width=1.0), 2**53 + 1)


def test_ratio_and_bool() -> None:
    """Given fractions or bool, when geometry runs, then fractions work and bool fails."""
    assert channel.flow_area(channel.Section(width=Fraction(3)), Fraction(2)) == 6.0
    with pytest.raises(TypeError):
        channel.flow_area(channel.Section(width=3.0), True)
