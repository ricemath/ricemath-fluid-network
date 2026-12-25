# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs: a fallback that runs only after numeric dispatch fails.

An input is uncertain when it has the attributes ``nominal`` and ``std_dev``. Correlation between
two inputs is read from the object: the same object twice is fully correlated; otherwise a
``correlation(other)`` method, or a ``covariance(other)`` method, is used when it exists.
The result is ``value + sum(g[i] * (x[i] - x[i].nominal))``, built with the operators of the
caller's class.
"""

import ctypes as ct
import math
import warnings
from collections.abc import Sequence
from typing import cast

from ._errors import ERRORS, Dynamic, check
from ._native import LIB, TYPES, ctype

# Inputs and outputs of each C propagation function, in plain-call order.
PROPAGATED = {
    "reynolds": 1,
    "darcy_friction_factor": 1,
    "colebrook_friction_factor": 2,
    "churchill_friction_factor": 1,
    "haaland_friction_factor": 1,
    "darcy_weisbach_loss": 2,
    "emitter_flow": 2,
    "pressure_demand": 2,
    "hazen_williams_resistance": 1,
    "hazen_williams_loss": 2,
    "manning_loss": 2,
    "minor_loss": 2,
    "pump_curve_one_point": 3,
    "bulk_decay": 1,
    "wall_rate_first_order": 1,
    "pipe_travel_time": 1,
    "pipe_step_outlet_lag": 1,
    "tank_cmix_step": 1,
    "hazen_williams_loss_rhw": 2,
    "darcy_weisbach_loss_cw": 2,
}
NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input interval reaches its range limit or a nearby formula seam."""


class UncertainResult:
    """Fields of a multi-field result; an unavailable field is None with a reason."""

    __slots__ = ("_fields", "unavailable")

    def __init__(self, fields: Sequence[object], unavailable: dict[int, str]) -> None:
        """Keep the fields and the reasons by field index."""
        self._fields, self.unavailable = tuple(fields), unavailable

    def __getitem__(self, index: int) -> Dynamic:
        """Return one field."""
        return self._fields[index]

    def __len__(self) -> int:
        """Return the number of fields."""
        return len(self._fields)

    def __repr__(self) -> str:
        """Print the fields and the reasons of unavailable fields."""
        return f"UncertainResult({self._fields!r}, unavailable={self.unavailable!r})"


def is_uncertain(value: Dynamic) -> bool:
    """Inspect the attributes only; the numeric path never calls this."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def has_uncertain_batch(value: Dynamic) -> bool:
    """Return True for a list or tuple that holds an uncertain element."""
    return isinstance(value, (list, tuple)) and any(is_uncertain(item) for item in value)


def _error(index: int, field: str, reason: str) -> Exception:
    detail = TYPES["FluidnetworkErrorDetail"]()
    detail.field, detail.reason = field.encode()[:31], reason.encode()[:127]
    return ERRORS[0](1 + 256 * (index + 1), detail)


def _deviation(value: Dynamic, index: int) -> float:
    deviation = float(value.std_dev)
    if not math.isfinite(deviation) or deviation < 0:
        raise _error(index, "std_dev", "std_dev must be finite and not negative")
    return deviation


def _correlation(first: Dynamic, second: Dynamic, sd: tuple[float, float]) -> float:
    if sd[0] == 0 or sd[1] == 0:
        return 0.0
    if first is second:
        return 1.0
    method: Dynamic = getattr(first, "correlation", None)
    if callable(method):
        return float(cast("float", method(second)))
    method = getattr(first, "covariance", None)
    if callable(method):
        return float(cast("float", method(second))) / (sd[0] * sd[1])
    return 0.0


def _matrix(values: list[Dynamic], sds: list[float], suffix: str) -> Dynamic:
    count = len(values)
    flat = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    found = False
    for i in range(count):
        for j in range(i + 1, count):
            if is_uncertain(values[i]) and is_uncertain(values[j]):
                rho = _correlation(values[i], values[j], (sds[i], sds[j]))
                if rho != 0.0:
                    found = True
                    flat[i * count + j] = flat[j * count + i] = rho
    kind: Dynamic = ctype("d", suffix)
    return (kind * len(flat))(*flat) if found else None


def propagate(
    name: str, suffix: str, parameters: Sequence[str], args: Sequence[Dynamic]
) -> Dynamic:
    """Evaluate one call with uncertain inputs through the C propagation function.

    Raises:
        TypeError: An uncertain element is in a list.
        FluidNetworkError: A deviation is invalid, or C reports a failure.

    """
    for parameter, value in zip(parameters, args, strict=True):
        if has_uncertain_batch(value):
            message = f"{parameter}: uncertain elements in a batch are not supported"
            raise TypeError(message)
    count, outputs = len(args), PROPAGATED[name]
    nominals, sds = [], []
    for index, value in enumerate(args):
        if is_uncertain(value):
            sds.append(_deviation(value, index))
            nominals.append(float(value.nominal))
        else:
            sds.append(0.0)
            nominals.append(float(value))
    number: Dynamic = ctype("d", suffix)
    corr = _matrix(list(args), sds, suffix)
    out_value, out_sd = (number * outputs)(), (number * outputs)()
    out_note, out_grad = (ct.c_int32 * outputs)(), (number * (outputs * count))()
    detail = TYPES["FluidnetworkErrorDetail"]()
    native = getattr(LIB, f"rm_fluidnetwork_{name}_propagate{suffix}")
    status = native(
        (number * count)(*nominals), (number * count)(*sds), corr, out_value, out_sd,
        out_note, out_grad, ct.byref(detail),
    )  # fmt: skip
    check(status, detail)
    fields: list[Dynamic] = []
    unavailable: dict[int, str] = {}
    for k in range(outputs):
        _field(
            k, (out_note[k], out_value[k], out_grad), (args, sds, parameters), (fields, unavailable)
        )
    if len(unavailable) == outputs:
        first = parameters[0] if outputs == 1 else "all outputs"
        raise _error(0, first, "; ".join(unavailable.values()))
    if outputs == 1:
        return fields[0]
    return UncertainResult(fields, unavailable)


def _field(
    k: int, row: tuple[int, float, Dynamic], inputs: tuple[Dynamic, ...], sink: tuple[Dynamic, ...]
) -> None:
    """Build output k: warn near a limit, mark it unavailable, or add the gradient terms."""
    note, nominal, grad = row
    args, sds, parameters = inputs
    fields, unavailable = sink
    count = len(args)
    position = (note >> 8) - 1
    named = parameters[position] if 0 <= position < count else ""
    if note & 255 == NOTE_UNAVAILABLE:
        fields.append(None)
        unavailable[k] = f"unavailable: {named}" if named else "unavailable"
        return
    if note & 255 == NOTE_NEAR_LIMIT:
        warnings.warn(NearLimitWarning(f"{named or 'seam'}: near limit"), stacklevel=6)
    result: Dynamic = nominal
    for i in range(count):
        if is_uncertain(args[i]) and sds[i] != 0.0:
            result = result + grad[k * count + i] * (args[i] - args[i].nominal)
    fields.append(result)
