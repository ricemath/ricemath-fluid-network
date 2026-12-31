"""Generate the PHP package files from the C headers. Option: --check."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HEADERS = (
    "capi/include/ricemath_fluidnetwork.h",
    "capi/include/ricemath_fluid_network_uncertain.h",
    "capi/include/ricemath_fluidnetwork_forms.h",
)
DECL = "php/src/declarations.h"
WRAPPER = "php/src/FluidNetwork.php"
PAGE = "php/README.md"
BEGIN = "<!-- php-functions:begin -->"
END = "<!-- php-functions:end -->"
SCALARS = {"double": "float", "float": "float", "int32_t": "int", "size_t": "int"}
OUT_NAMES = ("out", "count", "written")
UNITS = {
    "q": "m^3/s",
    "flow": "m^3/s",
    "inflow": "m^3/s",
    "outflow": "m^3/s",
    "length": "m",
    "diameter": "m",
    "radius": "m",
    "roughness": "m",
    "pressure": "m",
    "head": "m",
    "level": "m",
    "target": "m",
    "dt": "s",
    "time": "s",
    "travel_time": "s",
    "step": "s",
    "viscosity": "m^2/s",
    "volume": "m^3",
    "speed": "1",
    "c": "1",
    "n": "1",
    "k": "1",
    "re": "1",
    "rel_roughness": "1",
    "exponent": "1",
    "coefficient": "-",
    "c0": "mg/L",
    "conc": "mg/L",
    "c_in": "mg/L",
    "c_old": "mg/L",
    "c_new": "mg/L",
}
FILE_HEAD = "DO NOT EDIT: written by tools/gen_php.py from the C headers."
FUNC_RE = re.compile(
    r"(?:/\*(?P<doc>(?:(?!\*/).)*)\*/\s*)?(?P<ret>const char \*|int32_t )\s*"
    r"(?P<name>rm_\w+)\((?P<args>.*?)\);",
    re.DOTALL,
)
ARRPTR_RE = re.compile(r"^(?P<base>[\w\s]+?)\s*\(\*(?P<name>\w+)\)(?P<dims>(?:\[\d+\])+)$")


@dataclass
class Param:
    """One C parameter."""

    name: str
    base: str
    const: bool = False
    ptr: bool = False
    dims: tuple[int, ...] = ()
    callback: bool = False
    ctype: str = ""


@dataclass
class Func:
    """One C function with its generated PHP method."""

    name: str
    doc: str
    ret: str
    params: list[Param]
    has_detail: bool
    method: str = ""
    lines: list[str] = field(default_factory=list)


def camel(name: str) -> str:
    """Give the lowerCamelCase form of a snake_case name."""
    return re.sub(r"_([a-z0-9])", lambda m: m.group(1).upper(), name)


def split_args(args: str) -> list[str]:
    """Split a C parameter list at the commas outside parentheses."""
    parts, depth, cur = [], 0, ""
    for ch in args:
        depth += (ch == "(") - (ch == ")")
        if ch == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        parts.append(cur.strip())
    return [p for p in parts if p != "void"]


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    text = " ".join(text.split())
    cb = re.match(r"^.*\(\*(\w+)\)\(.*\)$", text)
    if cb:
        return Param(cb.group(1), "callback", callback=True, ctype=text)
    ap = ARRPTR_RE.match(text)
    if ap:
        dims = tuple(int(d) for d in re.findall(r"\d+", ap.group("dims")))
        base = ap.group("base").replace("const", "").strip()
        const = "const" in ap.group("base")
        return Param(ap.group("name"), base, const=const, ptr=True, dims=dims, ctype=text)
    ptr = "*" in text
    words = text.replace("*", " ").split()
    const = words[0] == "const"
    base = " ".join(w for w in words[:-1] if w != "const")
    return Param(words[-1], base, const, ptr, ctype=text)


def parse_headers(root: Path) -> tuple[list[str], list[Func]]:
    """Read the typedef lines and the functions of the headers."""
    types: dict[str, str] = {}
    funcs: dict[str, Func] = {}
    for header in HEADERS:
        text = (root / header).read_text(encoding="utf-8")
        for line in text.splitlines():
            if line.startswith("typedef "):
                types.setdefault(line.rstrip(";").split()[-1], line)
        for m in FUNC_RE.finditer(text):
            params = [parse_param(a) for a in split_args(m.group("args"))]
            detail = bool(params) and params[-1].name == "detail"
            doc = " ".join((m.group("doc") or "").replace("*", " ").split())
            ret = "string" if "char" in m.group("ret") else "int"
            kept = params[:-1] if detail else params
            funcs[m.group("name")] = Func(m.group("name"), doc, ret, kept, detail)
    return list(types.values()), list(funcs.values())


def method_name(cname: str) -> str:
    """Give the PHP method name of a C function."""
    return camel(re.sub(r"^rm_fluid_?network_", "", cname))


def base_name(cname: str) -> str:
    """Give the plain function name that a C function belongs to."""
    base = re.sub(r"^rm_fluid_?network_", "", cname)
    base = re.sub(r"_u$", "", base)
    base = re.sub(r"_propagate(_f32)?$", "", base)
    return re.sub(r"_f32$", "", base)


def is_measured(p: Param) -> bool:
    """Tell whether the parameter is a measured value passed by value."""
    return not p.ptr and p.base.startswith("rm_measured") and "_out" not in p.base


def has_len(params: list[Param], i: int) -> bool:
    """Tell whether the parameter after i is the length of parameter i."""
    return i + 1 < len(params) and params[i + 1].name == params[i].name + "_len"


def is_out(params: list[Param], i: int) -> bool:
    """Tell whether parameter i is a result that the wrapper returns."""
    p = params[i]
    return p.ptr and not p.const and p.name in OUT_NAMES and not has_len(params, i)


def php_type(p: Param) -> str:
    """Give the PHP parameter type."""
    if p.callback:
        return "\\Closure"
    if p.ptr or p.dims or (p.base not in SCALARS and not is_measured(p)):
        return "mixed"
    return "Measured" if is_measured(p) else SCALARS[p.base]


def out_info(p: Param) -> tuple[str, str, str]:
    """Give the C type to allocate, the return expression and the PHP type of an out."""
    if p.dims:
        n = p.dims[0]
        return f"{p.base}[{n}]", f"Library::items($o, {n})", "array"
    if p.base in SCALARS:
        return p.base, "$o->cdata", SCALARS[p.base]
    if p.base.startswith("rm_measured_out"):
        return p.base, "Library::measured($o)", "MeasuredOut"
    if p.base.startswith("rm_fluid_network_result"):
        count = 3 if "result3" in p.base else 2
        names = ("first", "second", "third")[:count]
        body = ", ".join(f"Library::measured($o->{n})" for n in names)
        return p.base, f"[{body}]", "array"
    return p.base, "$o", "mixed"


def convert(params: list[Param], i: int) -> tuple[list[str], list[str], list[str]]:
    """Give the PHP signature parts, the setup lines and the call arguments of parameter i."""
    p = params[i]
    var = "$" + camel(p.name)
    if is_measured(p):
        setup = f"${camel(p.name)}C = Library::measuredIn($ffi, '{p.base}', {var});"
        return [f"Measured {var}"], [setup], [f"${camel(p.name)}C"]
    if p.dims and p.const:
        return convert_tuple(params, i, var)
    if p.ptr and p.const and has_len(params, i):
        return convert_vec(p, var)
    return [f"{php_type(p)} {var}"], [], [var]


def convert_vec(p: Param, var: str) -> tuple[list[str], list[str], list[str]]:
    """Convert a PHP list or string to a C array with its length."""
    name = f"${camel(p.name)}C"
    if p.base == "uint8_t":
        setup = f"{name} = Library::bytes($ffi, {var});"
        return [f"string {var}"], [setup], [name, f"strlen({var})"]
    setup = f"{name} = Library::vector($ffi, '{p.base}', {var});"
    return [f"array {var}"], [setup], [name, f"count({var})"]


def convert_tuple(params: list[Param], i: int, var: str) -> tuple[list[str], list[str], list[str]]:
    """Convert a PHP list of numbers to a C array behind a pointer to an array."""
    p = params[i]
    name = f"${camel(p.name)}C"
    if has_len(params, i):
        setup = f"{name} = Library::table($ffi, '{p.base}', {p.dims[0]}, {var});"
        cast = f"$ffi->cast('{p.base}(*)[{p.dims[0]}]', {name})"
        return [f"array {var}"], [setup], [cast, f"count({var})"]
    dims = "".join(f"[{d}]" for d in p.dims)
    setup = f"{name} = Library::fixed($ffi, '{p.base}{dims}', {var});"
    return [f"array {var}"], [setup], [f"FFI::addr({name})"]


def propagate_counts(doc: str) -> tuple[int, int]:
    """Read the input and output counts of a propagate function from its comment."""
    m = re.search(r"Inputs: (\d+); outputs: (\d+)", doc)
    return (int(m.group(1)), int(m.group(2))) if m else (0, 0)


def build_propagate(f: Func, doc: str) -> list[str]:
    """Write the method of a propagate function."""
    inputs, outputs = propagate_counts(doc)
    ctype = "float" if f.name.endswith("_f32") else "double"
    sig = "array $value, array $stdDev, ?array $corr = null, bool $gradient = false"
    call = (
        f"return Library::propagate('{f.name}', '{ctype}', [{inputs}, {outputs}], "
        "$value, $stdDev, $corr, $gradient);"
    )
    head = f"    public static function {f.method}({sig}): PropagateResult"
    return [head, "    {", f"        {call}", "    }"]


def build_method(f: Func, doc: str) -> list[str]:
    """Write the PHP method of one C function."""
    if f.name.endswith(("_propagate", "_propagate_f32")):
        return build_propagate(f, doc)
    sig, setup, args, outs = [], [], [], []
    skip = 0
    for i, p in enumerate(f.params):
        if skip:
            skip -= 1
            continue
        if is_out(f.params, i):
            ctype, expr, ptype = out_info(p)
            setup.append(f"$o{len(outs)} = $ffi->new('{ctype}');")
            args.append(f"FFI::addr($o{len(outs)})")
            outs.append((p.name, expr.replace("$o", f"$o{len(outs)}"), ptype))
            continue
        s, u, a = convert(f.params, i)
        sig += s
        setup += u
        args += a
        skip = 1 if len(a) > 1 else 0
    return assemble(f, (sig, setup, args), outs)


Parts = tuple[list[str], list[str], list[str]]


def assemble(f: Func, parts: Parts, outs: list) -> list[str]:
    """Join the signature, setup, call and return of a method."""
    sig, setup, args = parts
    if len(outs) == 1:
        rtype, result = outs[0][2], outs[0][1]
    elif outs:
        rtype = "array"
        result = "[" + ", ".join(f"'{n}' => {e}" for n, e, _ in outs) + "]"
    else:
        rtype, result = f.ret, "$code"
    lines = [f"    public static function {f.method}({', '.join(sig)}): {rtype}", "    {"]
    lines.append("        $ffi = Library::ffi();")
    lines += [f"        {s}" for s in setup]
    call_args = args + (["FFI::addr($detail)"] if f.has_detail else [])
    if f.has_detail:
        lines.extend((
            "        $detail = $ffi->new('RmFluidnetworkErrorDetail');",
            f"        $code = $ffi->{f.name}({', '.join(call_args)});",
        ))
        lines.extend(("        Library::check($code, $detail);", f"        return {result};"))
    else:
        lines.extend((
            f"        $value = $ffi->{f.name}({', '.join(call_args)});",
            "        return $value;",
        ))
    lines.append("    }")
    return lines


def render_wrapper(funcs: list[Func]) -> str:
    """Write the PHP wrapper class."""
    out = ["<?php", f"// {FILE_HEAD}", "declare(strict_types=1);", ""]
    out += ["namespace RiceMath\\FluidNetwork;", "", "use FFI;", ""]
    out += ["/** Static methods over the C library, one for each C function. */"]
    out += ["final class FluidNetwork", "{"]
    for f in funcs:
        f.method = method_name(f.name)
        out.append("    /** " + (f.doc or f.name).replace("*/", "") + " */")
        out += build_method(f, f.doc)
        out.append("")
    out[-1] = "}"
    return "\n".join(out) + "\n"


def render_decl(types: list[str], root: Path) -> str:
    """Write the C declarations for FFI::cdef."""
    protos = []
    for header in HEADERS:
        text = (root / header).read_text(encoding="utf-8")
        protos += [" ".join(text[m.start("ret") : m.end()].split()) for m in FUNC_RE.finditer(text)]
    return "/* " + FILE_HEAD + " */\n" + "\n".join(types + protos) + "\n"


def crate_names(root: Path) -> list[str]:
    """Give the plain function names of the crate root."""
    names: list[str] = []
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    for stmt in re.findall(r"^pub use [^;]*;", text, re.MULTILINE | re.DOTALL):
        for word in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", stmt.partition("::")[2]):
            if word.islower() and word not in ("crate", "self") and word not in names:
                names.append(word)
    forms = {f"{n}{end}" for n in names for end in ("_u", "_propagate")}
    return [n for n in names if n not in forms]


def plain_paragraphs(root: Path) -> dict[str, str]:
    """Give the In-plain-words paragraph of each section of functions.md."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, body = part.partition("\n")
        m = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        if m:
            found[title.strip().strip("`").split("(")[0].strip("` ")] = " ".join(m.group(1).split())
    return found


def unit_of(name: str) -> str:
    """Give the unit text of an input name."""
    return UNITS.get(name, "-")


def describe_inputs(f: Func) -> str:
    """Describe the inputs of a function with their units."""
    names = []
    for i, p in enumerate(f.params):
        if is_out(f.params, i) or (p.name.endswith("_len") and p.name[:-4] in names):
            continue
        names.append(p.name)
    return ", ".join(f"`{n}` ({unit_of(n)})" for n in names) or "none"


def describe_result(f: Func) -> str:
    """Describe the result of a function."""
    for i, p in enumerate(f.params):
        if is_out(f.params, i):
            kind = f"{p.dims[0]} values" if p.dims else p.base
            return f"`{p.name}`: {kind}"
    return "text" if f.ret == "string" else "number"


def render_block(funcs: list[Func], root: Path) -> str:
    """Write the generated part of the page."""
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        groups.setdefault(base_name(f.name), []).append(f)
    rows = ["| Function | PHP methods | Inputs | Result |", "|---|---|---|---|"]
    for base, items in groups.items():
        first = items[0]
        forms = ", ".join(f"`{x.method}`" for x in items)
        rows.append(f"| `{base}` | {forms} | {describe_inputs(first)} | {describe_result(first)} |")
    paragraphs = plain_paragraphs(root)
    out = [BEGIN, "", *rows, ""]
    for name in crate_names(root):
        out.extend((f"### {name}\n", f"**In plain words:** {paragraphs.get(name, '')}\n"))
        if name in groups:
            out.append(f"PHP: `FluidNetwork::{groups[name][0].method}`\n")
        else:
            out.append(f"Not in this language: {name}\n")
    return "\n".join(out) + "\n" + END


def merge_page(page: str, block: str) -> str:
    """Put the generated block between the markers of the page."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return head + block + tail


def outputs(root: Path) -> dict[str, str]:
    """Give each generated file with its text."""
    types, funcs = parse_headers(root)
    funcs = [f for f in funcs if not f.name.endswith(("_ratio", "_i64"))]
    page_path = root / PAGE
    page = page_path.read_text(encoding="utf-8")
    files = {DECL: render_decl(types, root), WRAPPER: render_wrapper(funcs)}
    if BEGIN in page:
        files[PAGE] = merge_page(page, render_block(funcs, root))
    return files


def main() -> int:
    """Write the generated files, or with --check compare them."""
    root = Path.cwd()
    bad = False
    for name, text in outputs(root).items():
        path = root / name
        if "--check" in sys.argv[1:]:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_php: {name} is not up to date\n")
                bad = True
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
