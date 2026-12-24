"""Write the Fortran module from the C header. Option: --check (fail if the module is old)."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_fluidnetwork.h"
UNCERTAIN = ROOT / "capi/include/ricemath_fluid_network_uncertain.h"
MODULE = ROOT / "fortran/src/ricemath_fluidnetwork.f90"
TEST = ROOT / "fortran/test"
BASE = {
    "double": "real(c_double)",
    "float": "real(c_float)",
    "size_t": "integer(c_size_t)",
    "int32_t": "integer(c_int32_t)",
    "uint32_t": "integer(c_int32_t)",
    "uint64_t": "integer(c_int64_t)",
    "uint8_t": "integer(c_int8_t)",
}
ARRAYS = ("work", "heads", "flows", "a", "b", "factors")
HELPERS = """contains

  !> Text of a C string, for example the result of rm_fluidnetwork_version().
  function rm_string(address) result(text)
    type(c_ptr), intent(in) :: address
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    text = ''
    if (.not. c_associated(address)) return
    call c_f_pointer(address, chars, [256])
    do n = 1, size(chars)
      if (chars(n) == c_null_char) exit
      text = text//chars(n)
    end do
  end function rm_string

  !> Text of the field or reason array of an error detail.
  function rm_text_of(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: n
    text = ''
    do n = 1, size(chars)
      if (chars(n) == c_null_char) exit
      text = text//chars(n)
    end do
  end function rm_text_of

  !> Kind of a note: RM_FLUID_NETWORK_NOTE_NONE, _NEAR_LIMIT or _UNAVAILABLE.
  pure function rm_note_kind(note) result(kind)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: kind
    kind = mod(note, 256_c_int32_t)
  end function rm_note_kind

  !> Position of the input that a note names, counted from 1 in the argument order. 0 means no
  !> input.
  pure function rm_note_input(note) result(position)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: position
    position = note / 256_c_int32_t
  end function rm_note_input

  !> Text of a note. Give the input names of the call (for example rm_fluidnetwork_reynolds_inputs)
  !> to add the name of the input that the note names.
  function rm_note_text(note, names) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=*), intent(in), optional :: names(:)
    character(len=:), allocatable :: text
    text = rm_string(rm_fluid_network_note_text(note))
    if (.not. present(names)) return
    if (rm_note_input(note) < 1 .or. rm_note_input(note) > size(names)) return
    text = text//': '//trim(names(rm_note_input(note)))
  end function rm_note_text

end module ricemath_fluidnetwork
"""


def declare(ctype: str, names: str, attrs: str = "") -> str:
    """Give one Fortran declaration line."""
    return f"{ctype}{attrs} :: {names}"


def field(text: str) -> str:
    """Give the declaration of one struct field."""
    words = text.replace("const ", "").split()
    kind, name = words[0], words[-1]
    if name.startswith("*") or "(*" in text:
        if "(*" in text:
            found = re.search(r"\(\*(\w+)\)", text)
            return declare("type(c_funptr)", found.group(1) if found else "")
        return declare("type(c_ptr)", name.lstrip("*"))
    if kind == "char":
        short, _, length = name.rstrip("]").partition("[")
        return declare("character(kind=c_char)", f"{short}({length})")
    return declare(BASE.get(kind, f"type({kind})"), name)


def split_params(text: str) -> list[str]:
    """Split a C parameter list at the commas outside parentheses."""
    parts, depth, current = [], 0, ""
    for char in text:
        depth += (char == "(") - (char == ")")
        if char == "," and depth == 0:
            parts.append(current.strip())
            current = ""
        else:
            current += char
    return [*parts, current.strip()]


def param(text: str) -> tuple[str, str]:
    """Give the name and the declaration of one C parameter."""
    if text == "void *ctx" or text.startswith("void (*"):
        name = "ctx" if text == "void *ctx" else "loss"
        kind = "type(c_ptr)" if name == "ctx" else "type(c_funptr)"
        return name, declare(kind, name, ", value")
    const = text.startswith("const ")
    text = text.removeprefix("const ")
    kind, rest = text.split(" ", 1)
    ftype = BASE.get(kind, f"type({kind})")
    intent = ", intent(in)" if const else ", intent(inout)"
    fixed = re.fullmatch(r"\(\*(\w+)\)((?:\[\d+\])+)", rest)
    if fixed:
        name = fixed.group(1)
        dims = re.findall(r"\d+", fixed.group(2))[::-1]
        if name == "curve" and dims == ["2"]:
            dims = ["2", "*"]
        return name, declare(ftype, f"{name}({', '.join(dims)})", intent)
    if rest.startswith("*"):
        name = rest.lstrip("*")
        if name == "detail":
            return name, declare(ftype, name, ", intent(inout), optional")
        if name == "text":
            return name, declare("character(kind=c_char)", "text(*)", intent)
        shape = f"{name}(*)" if name in ARRAYS else name
        return name, declare(ftype, shape, intent)
    return rest, declare(ftype, rest, ", value")


def interface(result: str, name: str, params: str) -> list[str]:
    """Give the interface lines of one C function."""
    items = [] if params == "void" else [param(p) for p in split_params(params)]
    results = {"int32_t": "integer(c_int32_t)", "const char *": "type(c_ptr)"}
    lines = [f"    function {name}( &"]
    lines += [f"        {n}{',' if i + 1 < len(items) else ''} &" for i, (n, _) in enumerate(items)]
    lines += [f"        ) result(status) bind(c, name='{name}')", "      import"]
    lines += [f"      {d}" for _, d in items]
    lines += [f"      {results[result]} :: status", f"    end function {name}"]
    return lines


NOTE_PATTERN = r"Inputs: (\d+); outputs: (\d+)[^\n]*\*/\nint32_t (rm_fluidnetwork_\w+?)_propagate\("
MEASURED_TYPES = """
  !> A real input with its standard deviation. A standard deviation of 0 means an exact input.
  type, bind(c) :: RmMeasured
    real(c_double) :: value, std_dev
  end type RmMeasured

  !> A real output with its standard deviation and its note. Read the note after every call.
  type, bind(c) :: RmMeasuredOut
    real(c_double) :: value, std_dev
    integer(c_int32_t) :: note
  end type RmMeasuredOut

  type, bind(c) :: RmMeasured_f32
    real(c_float) :: value, std_dev
  end type RmMeasured_f32

  type, bind(c) :: RmMeasuredOut_f32
    real(c_float) :: value, std_dev
    integer(c_int32_t) :: note
  end type RmMeasuredOut_f32
"""
NOTE_INTERFACE = """    function rm_fluid_network_note_text(note) result(text) &
        bind(c, name='rm_fluid_network_note_text')
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: text
    end function rm_fluid_network_note_text"""


def measured_plan(plain: str, uncertain: str) -> dict[str, tuple[list[str], int, int]]:
    """Give the input names and the input and output counts of each propagate call."""
    counts = {name: (int(i), int(o)) for i, o, name in re.findall(NOTE_PATTERN, uncertain)}
    plan = {}
    for _, name, params in re.findall(r"(int32_t )(rm_fluidnetwork_\w+)\((.*?)\);", plain):
        if name in counts:
            names = [param(p)[0] for p in split_params(params)][:-2]
            plan[name] = (names, *counts[name])
    return plan


def propagate_interface(name: str, kind: str, suffix: str) -> list[str]:
    """Give the interface lines of one C propagate function."""
    name = f"{name}_propagate{suffix}"
    return [
        f"    function {name}(value, std_dev, corr, out_value, out_std_dev, out_note, &",
        "        out_grad, detail) &",
        f"        result(status) bind(c, name='{name}')",
        "      import",
        f"      real({kind}), intent(in) :: value(*), std_dev(*)",
        "      type(c_ptr), value :: corr",
        f"      real({kind}), intent(inout) :: out_value(*), out_std_dev(*)",
        "      integer(c_int32_t), intent(inout) :: out_note(*)",
        "      type(c_ptr), value :: out_grad",
        "      type(RmFluidnetworkErrorDetail), intent(inout), optional :: detail",
        "      integer(c_int32_t) :: status",
        f"    end function {name}",
    ]


def measured_function(name: str, kind: str, suffix: str, names: list[str], n_out: int) -> list[str]:
    """Give the module procedure of one measured call."""
    n_in = len(names)
    base = name.removesuffix(suffix)
    args = ", ".join([*names, "out", "detail", "corr", "grad"])
    out_decl = "out" if n_out == 1 else f"out({n_out})"
    ins = ", ".join(names)
    lines = [
        (
            "  !> Plain call with measured inputs: outputs, gradients grad(output, input), notes."
            f" Calls {base}_propagate{suffix}."
        ),
        f"  function {name}_measured({args}) result(status)",
        f"    type(RmMeasured{suffix}), intent(in) :: {ins}",
        f"    type(RmMeasuredOut{suffix}), intent(inout) :: {out_decl}",
        "    type(RmFluidnetworkErrorDetail), intent(inout), optional :: detail",
        f"    real({kind}), intent(in), optional :: corr(:,:)",
        f"    real({kind}), intent(inout), optional :: grad(:,:)",
        "    integer(c_int32_t) :: status",
        f"    real({kind}) :: v({n_in}), s({n_in}), ov({n_out}), os({n_out})",
        f"    real({kind}), target :: cm({n_in * n_in}), g({n_out * n_in})",
        f"    integer(c_int32_t) :: on({n_out})",
        "    type(c_ptr) :: cp",
        "    integer :: i, j",
        "    status = RM_FLUIDNETWORK_INVALID_INPUT",
        "    if (present(grad)) then",
        f"      if (size(grad, 1) /= {n_out} .or. size(grad, 2) /= {n_in}) return",
        "    end if",
        "    cp = c_null_ptr",
        "    if (present(corr)) then",
        f"      if (size(corr, 1) /= {n_in} .or. size(corr, 2) /= {n_in}) return",
        f"      do i = 1, {n_in}",
        f"        do j = 1, {n_in}",
        f"          cm((i - 1)*{n_in} + j) = corr(i, j)",
        "        end do",
        "      end do",
        "      cp = c_loc(cm)",
        "    end if",
        "    v = [" + ", ".join(f"{n}%value" for n in names) + "]",
        "    s = [" + ", ".join(f"{n}%std_dev" for n in names) + "]",
        "    status = " + f"{base}_propagate{suffix}(v, s, cp, ov, os, on, c_loc(g), detail)",
        "    if (status /= RM_FLUIDNETWORK_OK) return",
        f"    do i = 1, {n_out}",
    ]
    target = "out" if n_out == 1 else "out(i)"
    lines += [
        f"      {target}%value = ov(i)",
        f"      {target}%std_dev = os(i)",
        f"      {target}%note = on(i)",
    ]
    lines += [
        "    end do",
        "    if (present(grad)) then",
        f"      do i = 1, {n_out}",
        f"        do j = 1, {n_in}",
        f"          grad(i, j) = g((i - 1)*{n_in} + j)",
        "        end do",
        "      end do",
        "    end if",
        f"  end function {name}_measured",
        "",
    ]
    return lines


def render(header: str, uncertain: str) -> tuple[str, list[str], list[str]]:
    """Give the module text, the type names and the function names."""
    out = [
        "! Generated by python3 -I fortran/tools/gen.py. Do not edit by hand.",
        "!> Fortran interface to the C library ricemath-fluid-network.",
        "module ricemath_fluidnetwork",
        "  use, intrinsic :: iso_c_binding",
        "  implicit none",
        "  public",
        "",
    ]
    out += [
        f"  integer(c_int32_t), parameter :: {n} = {v}"
        for n, v in re.findall(r"^#define (RM_FLUIDNETWORK_\w+) (\d+)$", header, re.MULTILINE)
    ]
    types = []
    for body, name in re.findall(r"^typedef struct \{ (.*) \} (\w+);$", header, re.MULTILINE):
        types.append(name)
        out += ["", f"  type, bind(c) :: {name}"]
        out += [f"    {field(f.strip())}" for f in body.split(";") if f.strip()]
        out += [f"  end type {name}"]
    out += [MEASURED_TYPES]
    notes = re.findall(r"^#define (RM_FLUID_NETWORK_NOTE_\w+) (\d+)$", uncertain, re.MULTILINE)
    out += [f"  integer(c_int32_t), parameter :: {n} = {v}" for n, v in notes]
    plan = measured_plan(header, uncertain)
    for name, (inputs, _, _) in plan.items():
        quoted = ", ".join(f"'{n}'" for n in inputs)
        out += [
            (
                f"  character(len=24), parameter :: {name}_inputs({len(inputs)}) ="
                f" [character(len=24) :: {quoted}]"
            )
        ]
    out += ["", "  interface"]
    pattern = r"(int32_t |const char \*)(rm_fluidnetwork_\w+)\((.*?)\);"
    names = []
    found = re.findall(pattern, header)
    for result, name, params in found:
        names.append(name)
        out += interface(result.strip() if result.startswith("int") else result, name, params)
    for name in plan:
        out += propagate_interface(name, "c_double", "") + propagate_interface(
            name, "c_float", "_f32"
        )
    out += [NOTE_INTERFACE, "  end interface"]
    functions = []
    for _, name, _ in found:
        base = name.removesuffix("_f32")
        if base not in plan:
            continue
        kind, suffix = ("c_float", "_f32") if name.endswith("_f32") else ("c_double", "")
        out += [
            "",
            f"  interface {name}",
            f"    procedure {name}",
            f"    module procedure {name}_measured",
        ]
        out += [f"  end interface {name}"]
        functions += measured_function(name, kind, suffix, plan[base][0], plan[base][2])
    head, _, tail = HELPERS.partition("contains\n\n")
    out += ["", head + "contains\n", *functions, tail]
    return "\n".join(out), types, names


def renames(types: list[str], names: list[str], suffix: str) -> str:
    """Give the `use` list of a replay module: one short name for both precisions."""
    pairs = []
    for name in names:
        short = name.removeprefix("rm_fluidnetwork_")
        if short.endswith("_f32") or f"{name}_f32" not in names:
            continue
        pairs.append(f"c_{short} => {name}{suffix}")
    for name in types:
        other = name[: -len("_f64")] + "_f32" if name.endswith("_f64") else f"{name}_f32"
        if other not in types:
            continue
        short = "T" + name.removeprefix("Rm").removesuffix("_f64")
        pairs.append(f"{short} => {other if suffix else name}")
    lines = ["! Generated by python3 -I fortran/tools/gen.py. Do not edit by hand."]
    lines.append("  use ricemath_fluidnetwork, only: &")
    lines += [f"    {p}, &" for p in pairs]
    lines.append("    RmInpCounts, RmInpOptions, RmText, RmSlice_RmText, RmSlice_u8, &")
    lines.append("    RmFluidnetworkErrorDetail")
    return "\n".join(lines) + "\n"


def main() -> int:
    """Write the generated files, or check them."""
    module, types, names = render(
        HEADER.read_text(encoding="utf-8"), UNCERTAIN.read_text(encoding="utf-8")
    )
    files = {
        MODULE: module,
        TEST / "names_f64.inc": renames(types, names, ""),
        TEST / "names_f32.inc": renames(types, names, "_f32"),
    }
    if "--check" in sys.argv[1:]:
        old = [p for p, t in files.items() if not p.is_file() or p.read_text(encoding="utf-8") != t]
        for path in old:
            print(f"fortran/tools/gen.py: {path.name} differs from the C header")
        return 1 if old else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"{len(names)} functions, {len(types)} types")
    return 0


if __name__ == "__main__":
    sys.exit(main())
