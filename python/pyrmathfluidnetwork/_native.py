# Copyright (c) 2026 Kevin J. Rice
"""Self-contained ctypes declarations in C export order; no native state is shared."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit library or the repository build could not be loaded."""


TYPES = {
    code: getattr(ct, "c_" + name)
    for code, name in zip(
        "dfziuqbcs",
        [
            "double",
            "float",
            "size_t",
            "int32",
            "uint32",
            "uint64",
            "uint8",
            "char",
            "char_p",
        ],
        strict=True,
    )
}
TYPES["v"] = None


def ctype(code: str, suffix: str = "") -> object:
    """Resolve a compact C kind, substituting single precision when requested."""
    if code.startswith("*"):
        return ct.POINTER(ctype(code[1:], suffix))
    if ":" in code:
        count, item = code.split(":", 1)
        return ctype(item, suffix) * int(count)
    return TYPES[
        ("f" if code == "d" and suffix else code)
        + (suffix if code not in "dfziuqbcvs" else "")
    ]


_STRUCTS = """
Slice data=*d len=z
Junction elevation=d demand=d
FixedHead head=d
Tank elevation=d init_level=d min_level=d max_level=d diameter=d
Pipe start=z end=z length=d diameter=d roughness=d minor_loss=d open=i
Options tolerance=d max_iterations=z
Stats iterations=z change=d
InpCounts junctions=z reservoirs=z tanks=z pipes=z
InpOptions units=i headloss=i
Text data=*b len=z
Law kind=i viscosity=d
Slice_RmJunction data=*Junction len=z
Slice_RmFixedHead data=*FixedHead len=z
Slice_RmTank data=*Tank len=z
Slice_RmPipe data=*Pipe len=z
EpsModel junctions=Slice_RmJunction reservoirs=Slice_RmFixedHead tanks=Slice_RmTank \
pipes=Slice_RmPipe law=Law pattern=Slice pattern_step=d hydraulic_step=d steps=z
Slice_u8 data=*b len=z
Slice_z data=*z len=z
EpsCurves counts=Slice_z values=Slice
EpsBuffers work=Slice scratch=Slice_u8
EpsResults heads=Slice flows=Slice levels=Slice
Network junctions=Slice_RmJunction fixed=Slice_RmFixedHead pipes=Slice_RmPipe scratch=Slice_u8
Slice_RmText data=*Text len=z
InpTables junction_ids=Slice_RmText junctions=Slice_RmJunction reservoir_ids=Slice_RmText \
reservoirs=Slice_RmFixedHead tank_ids=Slice_RmText tanks=Slice_RmTank \
pipe_ids=Slice_RmText pipes=Slice_RmPipe scratch=Slice_u8
FluidnetworkErrorDetail code=i set=u expected=q found=q index=q expected_value=d \
found_value=d field=32:c reason=128:c
"""
for _suffix in ("", "_f32"):
    for _row in _STRUCTS.strip().splitlines():
        _name, *_fields = _row.split()
        _members = [(f, ctype(k, _suffix)) for f, k in (p.split("=") for p in _fields)]
        # Reuse precision-independent records and their pointer types.
        TYPES[_name + _suffix] = (
            TYPES[_name]
            if _suffix
            and (
                _name == "FluidnetworkErrorDetail" or _members == TYPES[_name]._fields_
            )
            else type(_name + _suffix, (ct.Structure,), {"_fields_": _members})
        )
    _number = ctype("d", _suffix)
    _callback_args = (ct.c_size_t, _number, ct.POINTER(_number), ct.c_void_p)
    TYPES["callback" + _suffix] = ct.CFUNCTYPE(None, *_callback_args)


# Names, return kind and C argument kinds, outputs and detail last.
_DECLARATIONS = """
emitter_flow i d d d *2:d *FluidnetworkErrorDetail
pressure_demand i d d d d d *2:d *FluidnetworkErrorDetail
reynolds i d d d *d *FluidnetworkErrorDetail
darcy_friction_factor i d d *d *FluidnetworkErrorDetail
darcy_weisbach_loss i d d d d d *2:d *FluidnetworkErrorDetail
colebrook_friction_factor i d d *2:d *FluidnetworkErrorDetail
churchill_friction_factor i d d *d *FluidnetworkErrorDetail
haaland_friction_factor i d d *d *FluidnetworkErrorDetail
hazen_williams_resistance i d d d *d *FluidnetworkErrorDetail
hazen_williams_loss i d d d d *2:d *FluidnetworkErrorDetail
hazen_williams_loss_rhw i d d d d *2:d *FluidnetworkErrorDetail
darcy_weisbach_loss_cw i d d d d d *2:d *FluidnetworkErrorDetail
sparse_pcg_solve i *z z *z *d z *d z *d *d z d z *z *FluidnetworkErrorDetail
work_len i z z *z *FluidnetworkErrorDetail
check_slices i Network *d z *d z *d z *FluidnetworkErrorDetail
ldlt_solve i *d z *d z Slice_u8 *FluidnetworkErrorDetail
gga_solve i Network callback *v Options *d z *d z *d z *Stats *FluidnetworkErrorDetail
inp_counts i *b z *InpCounts *FluidnetworkErrorDetail
inp_read i *b z InpTables *InpOptions *FluidnetworkErrorDetail
flow_unit_factor i i *d *FluidnetworkErrorDetail
manning_loss i d d d d *2:d *FluidnetworkErrorDetail
minor_loss i d d d *2:d *FluidnetworkErrorDetail
pipe_loss i Law *Pipe d *2:d *FluidnetworkErrorDetail
pump_curve_one_point i d d *3:d *FluidnetworkErrorDetail
pump_curve_three_points i *3:2:d *3:d *FluidnetworkErrorDetail
pump_gain i *3:d d d *2:d *FluidnetworkErrorDetail
pump_flow_at_head i *3:d d d *2:d *FluidnetworkErrorDetail
tank_area i *Tank *d *FluidnetworkErrorDetail
tank_volume i *Tank d *d *FluidnetworkErrorDetail
tank_step i *Tank d d d *d *FluidnetworkErrorDetail
pattern_factor i *d z d d *d *FluidnetworkErrorDetail
curve_tank_volume i *2:d z d *d *FluidnetworkErrorDetail
curve_tank_level i *2:d z d *d *FluidnetworkErrorDetail
tank_fill_time i *Tank d d *d *FluidnetworkErrorDetail
curve_tank_fill_time i *2:d z d d *d *FluidnetworkErrorDetail
curve_tank_step i *2:d z d d d *d *FluidnetworkErrorDetail
eps_run i EpsModel Options EpsBuffers EpsResults *FluidnetworkErrorDetail
eps_run_curve_euler i EpsModel EpsCurves Options EpsBuffers EpsResults *FluidnetworkErrorDetail
eps_run_curve_trap i EpsModel EpsCurves Options EpsBuffers EpsResults *FluidnetworkErrorDetail
controls_apply_time i *d z *d z *d z *d z d i d *d z Slice_u8 *z *FluidnetworkErrorDetail
controls_apply_pressure i *d z *d z *d z *d z *d z *d z Slice_u8 *z *FluidnetworkErrorDetail
controls_apply_rules i *d z *d z *d z *d z *d z d *d *d z Slice_u8 *z *FluidnetworkErrorDetail
bulk_decay i d d d *d *FluidnetworkErrorDetail
wall_rate_first_order i d d d *d *FluidnetworkErrorDetail
node_mix i *d *d z *d *FluidnetworkErrorDetail
pipe_travel_time i d d d *d *FluidnetworkErrorDetail
pipe_step_outlet_lag i d d d d d *d *FluidnetworkErrorDetail
tank_cmix_step i d d d d d d *d *FluidnetworkErrorDetail
tank_fifo_outflow i *d *d z d *d *FluidnetworkErrorDetail
tank_lifo_outflow i *d *d z d *d *FluidnetworkErrorDetail
tank_event_time_lin i *Tank d d d *2:d *FluidnetworkErrorDetail
curve_tank_event_time_lin i *2:d z d d d *2:d *FluidnetworkErrorDetail
event_step i d d i *d *FluidnetworkErrorDetail
reynolds_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
darcy_friction_factor_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
colebrook_friction_factor_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
churchill_friction_factor_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
haaland_friction_factor_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
darcy_weisbach_loss_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
emitter_flow_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
pressure_demand_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
hazen_williams_resistance_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
hazen_williams_loss_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
manning_loss_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
minor_loss_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
pump_curve_one_point_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
bulk_decay_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
wall_rate_first_order_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
pipe_travel_time_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
pipe_step_outlet_lag_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
tank_cmix_step_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
hazen_williams_loss_rhw_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
darcy_weisbach_loss_cw_propagate i *d *d *d *d *d *i *d *FluidnetworkErrorDetail
error_kind i i
error_kind_name s i
version s
"""
PROTOTYPES = {}
for _row in _DECLARATIONS.strip().splitlines():
    _name, _result, *_args = _row.split()
    for _suffix in (
        ("",) if _name in {"error_kind", "error_kind_name", "version"} else ("", "_f32")
    ):
        PROTOTYPES[_name + _suffix] = (
            ctype(_result),
            [ctype(a, _suffix) for a in _args],
        )


LOADED: list[Path] = []  # The file that load() opened (one entry), for checks and diagnostics.


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it (it exports the C functions)."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin).resolve() if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load an explicit path, else the installed library, the repository build, or the pyo3 file.

    Raises:
        LibraryNotFoundError: The selected library cannot be opened.

    """
    name = {
        "win32": "ricemath_fluid_network_capi.dll",
        "darwin": "libricemath_fluid_network_capi.dylib",
    }.get(sys.platform, "libricemath_fluid_network_capi.so")
    here = Path(__file__).resolve().parent
    installed = here / "_lib" / name
    default = here.parents[1] / "target" / "release" / name
    explicit = os.environ.get("RICEMATH_FLUID_NETWORK_LIB")
    if explicit:
        selected = Path(explicit).resolve()
    else:
        selected = installed if installed.is_file() else default
    module = _module_file()
    if not explicit and not selected.is_file() and module is not None:
        selected = module
    try:
        library = ct.CDLL(str(selected))
        LOADED.append(selected)
    except OSError as error:
        message = (
            f"RICEMATH_FLUID_NETWORK_LIB={explicit!r}; installed library: {installed}; "
            f"repository library: {default}; pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_fluidnetwork_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
