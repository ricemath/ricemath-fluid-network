"""Exact ctypes ABI; all storage belongs to a single call or its caller."""
import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the override nor the repository library exists."""


def load() -> c.CDLL:
    """Load an explicit library path, or the repository release library."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    default = Path(__file__).resolve().parents[2] / "target/release"
    default /= "libricemath_fluid_network_capi" + suffix
    override = os.environ.get("RICEMATH_FLUID_NETWORK_LIB")
    path = Path(override) if override else default
    if not path.is_file():
        message = f"Library not found: RICEMATH_FLUID_NETWORK_LIB={override!r}; default={default}"
        raise LibraryNotFoundError(message)
    return c.CDLL(str(path.resolve()))


STRUCTS = """RmSlice data:*T len:size_t
RmJunction elevation:T demand:T
RmFixedHead head:T
RmTank elevation:T init_level:T min_level:T max_level:T diameter:T
RmPipe start:size_t end:size_t length:T diameter:T roughness:T minor_loss:T open:int32_t
RmOptions tolerance:T max_iterations:size_t
RmStats iterations:size_t change:T
RmInpCounts junctions:size_t reservoirs:size_t tanks:size_t pipes:size_t
RmInpOptions units:int32_t headloss:int32_t
RmText data:*uint8_t len:size_t
RmLaw kind:int32_t viscosity:T
RmSlice_RmJunction data:*RmJunction len:size_t
RmSlice_RmFixedHead data:*RmFixedHead len:size_t
RmSlice_RmTank data:*RmTank len:size_t
RmSlice_RmPipe data:*RmPipe len:size_t
RmEpsModel junctions:RmSlice_RmJunction reservoirs:RmSlice_RmFixedHead tanks:RmSlice_RmTank pipes:RmSlice_RmPipe law:RmLaw pattern:RmSlice pattern_step:T hydraulic_step:T steps:size_t
RmSlice_u8 data:*uint8_t len:size_t
RmEpsBuffers work:RmSlice scratch:RmSlice_u8
RmEpsResults heads:RmSlice flows:RmSlice levels:RmSlice
RmNetwork junctions:RmSlice_RmJunction fixed:RmSlice_RmFixedHead pipes:RmSlice_RmPipe scratch:RmSlice_u8
RmSlice_RmText data:*RmText len:size_t
RmInpTables junction_ids:RmSlice_RmText junctions:RmSlice_RmJunction reservoir_ids:RmSlice_RmText reservoirs:RmSlice_RmFixedHead tank_ids:RmSlice_RmText tanks:RmSlice_RmTank pipe_ids:RmSlice_RmText pipes:RmSlice_RmPipe scratch:RmSlice_u8
RmFluidnetworkErrorDetail code:int32_t set:uint32_t expected:uint64_t found:uint64_t index:uint64_t expected_value:T found_value:T field:char[32] reason:char[128]"""
PROTOTYPES = """emitter_flow coefficient:scalar exponent:scalar pressure:scalar out:out2
pressure_demand required:scalar p_min:scalar p_required:scalar pressure:scalar exponent:scalar out:out2
reynolds q:scalar diameter:scalar viscosity:scalar out:out
darcy_friction_factor re:scalar rel_roughness:scalar out:out
darcy_weisbach_loss q:scalar length:scalar diameter:scalar roughness:scalar viscosity:scalar out:out2
colebrook_friction_factor re:scalar rel_roughness:scalar out:out2
churchill_friction_factor re:scalar rel_roughness:scalar out:out
haaland_friction_factor re:scalar rel_roughness:scalar out:out
hazen_williams_resistance length:scalar diameter:scalar c:scalar out:out
hazen_williams_loss q:scalar length:scalar diameter:scalar c:scalar out:out2
work_len junctions:size pipes:size out:count
check_slices net:net work:input work_len:size heads:input heads_len:size flows:input flows_len:size
ldlt_solve a:buffer a_len:size b:buffer b_len:size scratch:scratch
gga_solve net:net loss:callback ctx:context options:options work:buffer work_len:size heads:buffer heads_len:size flows:buffer flows_len:size out:stats
inp_counts text:bytes text_len:size out:counts
inp_read text:bytes text_len:size tables:tables out:parsed
flow_unit_factor units:code out:out
manning_loss q:scalar length:scalar diameter:scalar n:scalar out:out2
minor_loss q:scalar diameter:scalar k:scalar out:out2
pipe_loss law:law pipe:pipe q:scalar out:out2
pump_curve_one_point flow:scalar head:scalar out:out3
pump_curve_three_points points:points out:out3
pump_gain curve:curve speed:scalar q:scalar out:out2
pump_flow_at_head curve:curve speed:scalar head:scalar out:out2
tank_area tank:tank out:out
tank_volume tank:tank level:scalar out:out
tank_step tank:tank level:scalar inflow:scalar dt:scalar out:out
pattern_factor factors:input factors_len:size step:scalar time:scalar out:out
curve_tank_volume curve:pairs curve_len:size level:scalar out:out
curve_tank_level curve:pairs curve_len:size volume:scalar out:out
tank_fill_time tank:tank level:scalar inflow:scalar out:out
curve_tank_fill_time curve:pairs curve_len:size level:scalar inflow:scalar out:out
curve_tank_step curve:pairs curve_len:size level:scalar inflow:scalar dt:scalar out:out
eps_run model:model options:options buffers:buffers results:results"""


def resolve(kind: str, types: dict) -> type:
    """Resolve a schema field, pointer or fixed array."""
    if kind.startswith("*"):
        return c.POINTER(resolve(kind[1:], types))
    if "[" in kind:
        base, count = kind.rstrip("]").split("[")
        return resolve(base, types) * int(count)
    return types[kind]


TYPES = {}
LIB = load()
for suffix, scalar in (("", c.c_double), ("_f32", c.c_float)):
    types = dict(T=scalar, size_t=c.c_size_t, int32_t=c.c_int32, uint8_t=c.c_uint8,
                 uint32_t=c.c_uint32, uint64_t=c.c_uint64, char=c.c_char)
    for row in STRUCTS.splitlines():
        name, *fields = row.split()
        types[name] = type(name + suffix, (c.Structure,), {"_fields_": [
            (field.split(":")[0], resolve(field.split(":")[1], types)) for field in fields]})
    types.update(scalar=scalar, size=c.c_size_t, code=c.c_int32, context=c.c_void_p,
                 callback=c.CFUNCTYPE(None, c.c_size_t, scalar, c.POINTER(scalar), c.c_void_p))
    for key, value in dict(input="*T", buffer="*T", bytes="*uint8_t", out="*T",
                           out2="*T[2]", out3="*T[3]", count="*size_t", counts="*RmInpCounts",
                           parsed="*RmInpOptions", stats="*RmStats", pipe="*RmPipe",
                           tank="*RmTank", curve="*T[3]", pairs="*T[2]").items():
        types[key] = resolve(value, types)
    types["points"] = c.POINTER((scalar * 2) * 3)
    for key, value in dict(net="Network", tables="InpTables", options="Options", scratch="Slice_u8",
                           law="Law", model="EpsModel", buffers="EpsBuffers", results="EpsResults").items():
        types[key] = types["Rm" + value]
    TYPES[suffix] = types
    for row in PROTOTYPES.splitlines():
        name, *fields = row.split()
        function = getattr(LIB, "rm_fluidnetwork_" + name + suffix)
        function.argtypes = [types[field.split(":")[1]] for field in fields] + [
            c.POINTER(types["RmFluidnetworkErrorDetail"])]
        function.restype = c.c_int32
for name, result, arguments in (("error_kind", c.c_int32, [c.c_int32]),
                                ("error_kind_name", c.c_char_p, [c.c_int32]),
                                ("version", c.c_char_p, [])):
    function = getattr(LIB, "rm_fluidnetwork_" + name)
    function.argtypes, function.restype = arguments, result
