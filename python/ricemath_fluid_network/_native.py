# Copyright (c) 2026 Kevin J. Rice
"""Self-contained ctypes declarations in C export order; no native state is shared."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit library or the repository build could not be loaded."""


TYPES = dict(
    zip(
        "dfziuqbcvs",
        (
            ct.c_double,
            ct.c_float,
            ct.c_size_t,
            ct.c_int32,
            ct.c_uint32,
            ct.c_uint64,
            ct.c_uint8,
            ct.c_char,
            None,
            ct.c_char_p,
        ),
        strict=True,
    ),
)


def ctype(code: str, suffix: str = "") -> type:
    """Resolve a compact C kind, substituting single precision when requested."""
    if code.startswith("*"):
        return ct.POINTER(ctype(code[1:], suffix))
    if ":" in code:
        count, item = code.split(":", 1)
        return ctype(item, suffix) * int(count)
    return TYPES[
        ("f" if code == "d" and suffix else code) + (suffix if code not in "dfziuqbcvs" else "")
    ]


_STRUCTS = (
    "Slice data=*d len=z\n"
    "Junction elevation=d demand=d\n"
    "FixedHead head=d\n"
    "Tank elevation=d init_level=d min_level=d max_level=d diameter=d\n"
    "Pipe start=z end=z length=d diameter=d roughness=d minor_loss=d open=i\n"
    "Options tolerance=d max_iterations=z\n"
    "Stats iterations=z change=d\n"
    "InpCounts junctions=z reservoirs=z tanks=z pipes=z\n"
    "InpOptions units=i headloss=i\n"
    "Text data=*b len=z\n"
    "Law kind=i viscosity=d\n"
    "Slice_RmJunction data=*Junction len=z\n"
    "Slice_RmFixedHead data=*FixedHead len=z\n"
    "Slice_RmTank data=*Tank len=z\n"
    "Slice_RmPipe data=*Pipe len=z\n"
    "EpsModel junctions=Slice_RmJunction reservoirs=Slice_RmFixedHead tanks=Slice_RmTank "
    "pipes=Slice_RmPipe law=Law pattern=Slice pattern_step=d hydraulic_step=d steps=z\n"
    "Slice_u8 data=*b len=z\n"
    "EpsBuffers work=Slice scratch=Slice_u8\n"
    "EpsResults heads=Slice flows=Slice levels=Slice\n"
    "Network junctions=Slice_RmJunction fixed=Slice_RmFixedHead pipes=Slice_RmPipe "
    "scratch=Slice_u8\n"
    "Slice_RmText data=*Text len=z\n"
    "InpTables junction_ids=Slice_RmText junctions=Slice_RmJunction reservoir_ids=Slice_RmText "
    "reservoirs=Slice_RmFixedHead tank_ids=Slice_RmText tanks=Slice_RmTank "
    "pipe_ids=Slice_RmText pipes=Slice_RmPipe scratch=Slice_u8\n"
    "FluidnetworkErrorDetail code=i set=u expected=q found=q index=q expected_value=d "
    "found_value=d field=32:c reason=128:c\n"
)
for _suffix in ("", "_f32"):
    for _row in _STRUCTS.strip().splitlines():
        _name, *_fields = _row.split()
        # Precision-independent records must be reused, including their pointer types.
        if _suffix and _name in {
            "Text",
            "Slice_u8",
            "Slice_RmText",
            "InpCounts",
            "InpOptions",
            "FluidnetworkErrorDetail",
        }:
            TYPES[_name + _suffix] = TYPES[_name]
            continue
        TYPES[_name + _suffix] = type(
            _name + _suffix,
            (ct.Structure,),
            {
                "_fields_": [
                    (field.split("=")[0], ctype(field.split("=")[1], _suffix)) for field in _fields
                ],
            },
        )
    TYPES["callback" + _suffix] = ct.CFUNCTYPE(
        None,
        ct.c_size_t,
        ctype("d", _suffix),
        ctype("*d", _suffix),
        ct.c_void_p,
    )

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
error_kind i i
error_kind_name s i
version s
"""
PROTOTYPES = {}
for _row in _DECLARATIONS.strip().splitlines():
    _name, _result, *_args = _row.split()
    for _suffix in ("",) if _name in {"error_kind", "error_kind_name", "version"} else ("", "_f32"):
        PROTOTYPES[_name + _suffix] = (ctype(_result), [ctype(a, _suffix) for a in _args])


def load() -> ct.CDLL:
    """Load an explicit path, otherwise the repository release library.

    Raises:
        LibraryNotFoundError: The selected library cannot be opened.

    """
    extension = (
        ".dll" if sys.platform == "win32" else (".dylib" if sys.platform == "darwin" else ".so")
    )
    default = Path(__file__).resolve().parents[2] / (
        "target/release/libricemath_fluid_network_capi" + extension
    )
    explicit = os.environ.get("RICEMATH_FLUID_NETWORK_LIB")
    try:
        library = ct.CDLL(str(Path(explicit).resolve() if explicit else default))
    except OSError as error:
        message = f"RICEMATH_FLUID_NETWORK_LIB={explicit!r}; repository library: {default}"
        raise LibraryNotFoundError(message) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_fluidnetwork_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
