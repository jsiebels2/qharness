import pytest
import qHarness


def test_sum_as_string():
    assert qHarness.sum_as_string(1, 1) == "2"
