# Copyright (c) 2026 Kevin J. Rice
"""Controls and rules through the C exports; the flat encoding is in docs/expansion/x30."""

import ctypes as ct
from collections.abc import Callable, Sequence
from typing import Any, cast

from ._errors import check
from ._native import LIB, TYPES, ctype

SCRATCH_BYTES = 4096


def _array(values: Sequence[float], suffix: str) -> ct.Array[Any]:
    element: Any = ctype("d", suffix)
    return (element * len(values))(*values)


def _records(suffix: str, groups: Sequence[Sequence[float]]) -> list[Any]:
    values: list[Any] = []
    for group in groups:
        values.extend((_array(group, suffix), len(group)))
    return values


def _build(name: str, suffix: str) -> Callable[..., Any]:
    native: Any = getattr(LIB, f"rm_fluidnetwork_controls_{name}{suffix}")

    def call(
        elevations: Sequence[float],
        fixed: Sequence[float],
        simple: Sequence[float],
        rules: Sequence[float],
        *extra: float | Sequence[float],
    ) -> tuple[bool, list[float]]:
        """Apply the controls; return (changed, new link states). Input lists are not changed."""
        values = _records(suffix, (elevations, fixed, simple, rules))
        lead: list[Any] = list(extra[:-1])
        links = cast("Sequence[float]", extra[-1])
        if name == "apply_time":
            previous, has_previous, time = lead
            values.extend((previous, int(has_previous), time))
        else:
            values.extend(_records(suffix, (lead[0],)))
            if name == "apply_rules":
                values.append(lead[1])
        target = _array(links, suffix)
        values.append(target)
        following = target
        if name == "apply_rules":
            following = _array(links, suffix)
            values.append(following)
        values.append(len(links) // 2)
        scratch = (ct.c_uint8 * SCRATCH_BYTES)()
        values.append(TYPES["Slice_u8"](scratch, SCRATCH_BYTES))
        out = ct.c_size_t()
        detail = TYPES["FluidnetworkErrorDetail"]()
        check(native(*values, ct.byref(out), ct.byref(detail)), detail)
        return bool(out.value), list(following)

    call.__name__ = f"controls_{name}{suffix}"
    return call


CONTROLS = {
    f"controls_{name}{suffix}": _build(name, suffix)
    for name in ("apply_time", "apply_pressure", "apply_rules")
    for suffix in ("", "_f32")
}
