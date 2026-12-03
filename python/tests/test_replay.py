# Copyright (c) 2026 Kevin J. Rice
"""Replay every native reference through the Python package with identical bits."""


def test_fixture_rows_replay() -> None:
    """Given reference rows, when replayed, then bits, status and detail match."""
    differences = []
    for row in read_rows():
        difference = compare_row(row)
        if difference and len(differences) < 10:
            differences.append(difference)
    assert not differences, "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the file, when decoded, then END and both precision catalogues agree."""
    rows = read_rows()
    assert {(row[1], int(row[2])) for row in rows} == {
        (precision, index) for precision in ("f64", "f32") for index in range(len(FUNCTIONS))
    }
