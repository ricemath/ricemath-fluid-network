# Copyright (c) 2026 Kevin J. Rice
"""Shared dispatch for generated scalar number forms; NumPy is never imported here."""

import ctypes as ct
import inspect
import math
import sys
from fractions import Fraction
from functools import wraps

from ._errors import ERRORS, check
from ._native import LIB, TYPES
from ._number_forms_data import FORMS


class Ratio(ct.Structure):
    """The exact pair used at the C boundary."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _checked_float(value):
    if isinstance(value, bool):
        raise TypeError("bool is not a real argument")
    number = float(value)
    if isinstance(value, (int, Fraction)) and value.denominator == 1 and number != value:
        raise ValueError("the integer is not exactly representable as float")
    return number


def _pair(value):
    if isinstance(value, bool) or not isinstance(value, (int, Fraction)):
        raise TypeError("ratio arguments must be int or Fraction")
    ratio = Fraction(value)
    for part in (ratio.numerator, ratio.denominator):
        if not -(2**63) <= part < 2**63:
            raise OverflowError("ratio components must fit in signed 64 bits")
    return Ratio(ratio.numerator, ratio.denominator)


def _fractions(result):
    values = result if isinstance(result, tuple) else (result,)
    fractions = tuple(Fraction.from_float(v) for v in values)
    return fractions if isinstance(result, tuple) else fractions[0]


def _exact_factory(name, parameters, count, plain, integer=False):
    signature = inspect.Signature([
        inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in parameters
    ])
    native = getattr(LIB, "rm_fluidnetwork_" + name + ("_i64" if integer else "_ratio"))
    item = ct.c_int64 if integer else Ratio
    output_type = Ratio if count == 1 else Ratio * count
    native.restype = ct.c_int32
    native.argtypes = [item] * len(parameters) + [ct.POINTER(output_type),
                                                ct.POINTER(TYPES["FluidnetworkErrorDetail"])]

    def function(*args, **kwargs):
        values = tuple(signature.bind(*args, **kwargs).arguments.values())
        if integer and any(type(v) is not int for v in values):
            raise TypeError("integer arguments must be int")
        try:
            pairs = [_pair(v) for v in values]
        except OverflowError:
            if integer:
                raise
            return _fractions(plain(*map(_checked_float, values)))
        if integer and any(p.den != 1 for p in pairs):
            raise TypeError("integer arguments must be int")
        inputs = [p.num for p in pairs] if integer else pairs
        output, detail = output_type(), TYPES["FluidnetworkErrorDetail"]()
        try:
            check(native(*inputs, ct.byref(output), ct.byref(detail)), detail)
        except ERRORS[3] as error:
            if error.reason != "the exact result does not fit in an rm_ratio":
                raise
            # Python can carry the exact bits when the C output pair is too small.
            rounded = plain(*(_checked_float(Fraction(p.num, p.den)) for p in pairs))
            return _fractions(rounded)
        results = [output] if isinstance(output, Ratio) else output
        fractions = tuple(Fraction(v.num, v.den) for v in results)
        return fractions[0] if count == 1 else fractions

    function.__name__ = name + ("_i64" if integer else "_ratio")
    function.__dict__["__signature__"] = signature
    return function


def _dispatch(plain, single, ratio, parameters):
    signature = inspect.Signature([
        inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in parameters
    ])

    @wraps(plain)
    def function(*args, **kwargs):
        values = tuple(signature.bind(*args, **kwargs).arguments.values())
        if any(isinstance(v, bool) for v in values):
            raise TypeError("bool is not a real argument")
        if all(type(v) is float for v in values):
            return plain(*args, **kwargs)
        numpy = sys.modules.get("numpy")
        if numpy is not None and all(isinstance(v, numpy.float32) for v in values):
            return single(*map(float, values))
        if any(isinstance(v, (int, Fraction)) for v in values):
            if all(isinstance(v, (int, Fraction)) for v in values):
                return ratio(*values)
            converted = tuple(
                _checked_float(v) if isinstance(v, (int, Fraction, float)) else v
                for v in values
            )
            return plain(*converted)
        return plain(*args, **kwargs)

    function.__dict__["__signature__"] = signature
    return function


def _single(plain):
    @wraps(plain)
    def function(*args, **kwargs):
        numpy = sys.modules.get("numpy")
        for value in (*args, *kwargs.values()):
            if not isinstance(value, (int, Fraction, float)) and not (
                numpy is not None and isinstance(value, numpy.float32)
            ):
                continue
            number = _checked_float(value)
            if math.isfinite(number) and not math.isfinite(ct.c_float(number).value):
                raise ValueError("argument is outside the finite f32 range")
        return plain(*args, **kwargs)

    return function


def install(namespace):
    """Install the generated forms after selection of the plain backend."""
    names = []
    for name, (parameters, count, _) in FORMS.items():
        ratio = _exact_factory(name, parameters, count, namespace[name])
        integer = _exact_factory(name, parameters, count, namespace[name], integer=True)
        single = _single(namespace[name + "_f32"])
        namespace[name] = _dispatch(namespace[name], single, ratio, parameters)
        namespace[name + "_f32"] = single
        namespace[name + "_ratio"] = ratio
        namespace[name + "_i64"] = integer
        names.extend((name + "_ratio", name + "_i64"))
    return names
