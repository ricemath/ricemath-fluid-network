"""Table-built wrappers; mutable sequences are copied back only after success."""
import ctypes as c
import inspect
from dataclasses import make_dataclass
from enum import IntEnum

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES

FlowUnits = IntEnum("FlowUnits", dict(zip("Cfs Gpm Mgd Imgd Afd Lps Lpm Mld Cmh Cmd".split(), range(10), strict=True)))
HeadlossFormula = IntEnum("HeadlossFormula", {"HazenWilliams": 0, "DarcyWeisbach": 1, "ChezyManning": 2})
Stats = make_dataclass("Stats", [("iterations", int), ("change", float)], frozen=True)
InpCounts = make_dataclass("InpCounts", [(key, int) for key in "junctions reservoirs tanks pipes".split()], frozen=True)
InpOptions = make_dataclass("InpOptions", [("units", FlowUnits), ("headloss", HeadlossFormula)], frozen=True)
PUBLIC = "emitter_flow pressure_demand reynolds darcy_friction_factor darcy_weisbach_loss colebrook_friction_factor churchill_friction_factor haaland_friction_factor hazen_williams_resistance hazen_williams_loss work_len check_slices ldlt_solve gga_solve inp_counts inp_read flow_unit_factor".split()


def build(kind: type, value: object) -> object:
    """Construct a C record or slice, retaining every nested allocation."""
    if isinstance(value, kind):
        return value
    if issubclass(kind, c.Structure):
        fields = kind._fields_
        if fields[0][0] == "data":
            array = build(fields[0][1]._type_ * len(value), value)
            return kind(array, len(value))
        if "scratch" in dict(fields):
            value = dict(value)
            count = sum(len(v) for v in value.values())
            value["scratch"] = bytes(128 * (count + 1))
        values = [value[key] for key, _ in fields] if isinstance(value, dict) else value
        return kind(*(build(typ, item) for (_, typ), item in zip(fields, values, strict=True)))
    if issubclass(kind, c.Array):
        return kind(*(build(kind._type_, item) for item in value))
    return value


def unpack(value: object) -> object:
    """Copy a C record or slice to independent Python values."""
    if isinstance(value, c.Structure):
        if hasattr(value, "data"):
            return [unpack(value.data[i]) for i in range(value.len)]
        return tuple(unpack(getattr(value, key)) for key, _ in value._fields_)
    return value


def factory(row: str, suffix: str) -> object:
    """Create one checked wrapper with the Rust parameter names."""
    name, *fields = row.split()
    fields = [field.split(":") for field in fields]
    hidden = {"ctx", "scratch", "out", "stats"}
    parameters = [key for key, _ in fields if key not in hidden and not key.endswith("_len")]
    signature = inspect.Signature([inspect.Parameter(key, inspect.Parameter.POSITIONAL_OR_KEYWORD,
                                  annotation=object) for key in parameters], return_annotation=object)
    types = TYPES[suffix]

    def call(*args: object, **kwargs: object) -> object:
        """Call the native function with independent buffers and detail storage."""
        values = signature.bind(*args, **kwargs).arguments
        buffers, faults = {}, []
        for key, kind in fields:
            if kind == "callback":
                def callback(index: int, flow: float, output: object, _context: object) -> None:
                    try:
                        output[0], output[1] = values["loss"](index, flow)
                    except BaseException as error:
                        faults.append(error)
                        output[0] = output[1] = float("nan")
                buffers[key] = types[kind](callback)
            elif key.endswith("_len"):
                buffers[key] = len(buffers[key[:-4]])
            elif key == "ctx":
                buffers[key] = None
            elif key == "scratch":
                buffers[key] = build(types[kind], bytes(16 * (len(values["a"]) + len(values["b"]) + 1)))
            elif key in {"out", "stats"}:
                buffers[key] = types[kind]._type_()
            elif kind in {"buffer", "input"}:
                buffers[key] = build(types["scalar"] * len(values[key]), values[key])
            elif kind == "bytes":
                text = values[key].encode() if isinstance(values[key], str) else values[key]
                buffers[key] = (c.c_uint8 * len(text)).from_buffer_copy(text)
            else:
                buffers[key] = build(types[kind], values[key])
        detail = types["RmFluidnetworkErrorDetail"]()
        code = getattr(LIB, "rm_fluidnetwork_" + name + suffix)(*buffers.values(), c.byref(detail))
        if faults:
            raise faults[0]
        check(code, detail)
        for key, kind in fields:
            if kind == "buffer":
                values[key][:] = buffers[key][:]
        if name == "inp_read":
            for key in values["tables"]:
                values["tables"][key][:] = unpack(getattr(buffers["tables"], key))
        output = buffers.get("out", buffers.get("stats"))
        if isinstance(output, c.Array):
            return tuple(output)
        if name == "inp_counts":
            return InpCounts(*unpack(output))
        if name == "inp_read":
            return InpOptions(FlowUnits(output.units), HeadlossFormula(output.headloss))
        if name == "gga_solve":
            return Stats(*unpack(output))
        return output.value if output is not None else None

    call.__name__, call.__doc__, call.__signature__ = name + suffix, f"Call {name} in SI units.", signature
    return call


FUNCTIONS = {row.split()[0] + suffix: factory(row, suffix)
             for row in PROTOTYPES.splitlines() if row.split()[0] in PUBLIC
             for suffix in ("", "_f32")}
