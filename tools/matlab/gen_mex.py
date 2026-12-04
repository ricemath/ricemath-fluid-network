"""Generate scalar MEX adapters and namespace wrappers from the public C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
BOUND = {
    "emitter_flow", "pressure_demand", "reynolds", "darcy_friction_factor", "darcy_weisbach_loss",
    "colebrook_friction_factor", "churchill_friction_factor", "haaland_friction_factor",
    "hazen_williams_resistance", "hazen_williams_loss", "work_len", "flow_unit_factor",
    "manning_loss",
    "minor_loss", "pipe_loss", "pump_curve_one_point", "pump_curve_three_points", "pump_gain",
    "pump_flow_at_head", "tank_area", "tank_volume", "tank_step", "tank_fill_time",
}
UNITS = {
    "q": "m^3/s", "flow": "m^3/s", "inflow": "m^3/s", "required": "m^3/s",
    "length": "m", "diameter": "m", "roughness": "m", "level": "m", "head": "m",
    "pressure": "m", "p_min": "m", "p_required": "m", "viscosity": "m^2/s", "dt": "s",
}


def convert(ctype: str, index: int) -> str:
    """Read a scalar with a checked integer conversion where needed."""
    value = f"read_number(args[{index}], item)"
    if ctype in {"size_t", "int32_t"}:
        return f"read_{ctype}({value})"
    return value if ctype == "double" else f"({ctype})({value})"


def argument(decl: str, fields: dict, *, single: bool) -> tuple[str, list[str], str]:
    """Describe a fixed scalar, struct, or fixed-array input."""
    name = re.search(r"\b(\w+)(?:\)\[[^;]*)?$", decl)[1]
    ctype = decl.removeprefix("const ").split()[0]
    actual = ctype.replace("double", "float") if single else ctype
    if ctype in fields:
        actual += "_f32" if single else ""
        entries = fields[ctype]
        return name, [f"{name}.{field}" for _, field in entries], actual
    if "[" in decl:
        count = 6 if name == "points" else 3
        entries = [f"{name}({i // 2 + 1}, {i % 2 + 1})" if count == 6
                   else f"{name}({i + 1})" for i in range(count)]
        return name, entries, actual
    return name, [name], actual


def adapter(name: str, params: list[str], fields: dict, *, single: bool) -> tuple[str, list[str]]:
    """Emit one typed adapter; arrays retain their C row ordering."""
    suffix = "_f32" if single else ""
    output = params[-2]
    width = int(re.search(r"\[(\d)\]", output)[1]) if "[" in output else 1
    outtype = "size_t" if "size_t" in output else ("float" if single else "double")
    lines = [f"static int32_t call_{name}{suffix}(const mxArray **args, size_t item,",
             "    double *result, RmFluidnetworkErrorDetail *detail) {"]
    expressions, calls = [], []
    for param in params[:-2]:
        argname, entries, ctype = argument(param, fields, single=single)
        base = ctype.removesuffix("_f32")
        types = [t.replace("double", "float") if single else t for t, _ in fields[base]] \
            if base in fields else [ctype] * len(entries)
        values = [convert(t, len(expressions) + i) for i, t in enumerate(types)]
        expressions.extend(entries)
        if len(entries) == 1:
            calls.append(values[0])
            continue
        dims = "[3][2]" if argname == "points" else "[3]"
        initial = ", ".join(values)
        if argname == "points":
            initial = ", ".join("{" + ", ".join(values[i:i + 2]) + "}" for i in (0, 2, 4))
        lines.append(f"    {ctype} {argname}{'' if base in fields else dims} = {{{initial}}};")
        calls.append(argname if "*" not in param else
                     (f"&{argname}" if base in fields else f"(const {ctype} (*){dims})&{argname}"))
    lines.append(f"    {outtype} out{f'[{width}]' if width > 1 else ''} = {{0}};")
    calls.extend(["&out", "detail"])
    lines.append(f"    const int32_t status = rm_fluidnetwork_{name}{suffix}({', '.join(calls)});")
    cast = "" if outtype == "double" else "(double)"
    lines.extend(f"    result[{i}] = {cast}out" + (f"[{i}];" if width > 1 else ";")
                 for i in range(width))
    lines.extend(["    return status;", "}"])
    return "\n".join(lines), expressions


def validation(params: list[str], fields: dict) -> list[str]:
    """Reject malformed records and fixed arrays before extracting their entries."""
    lines = []
    for param in params:
        name, entries, ctype = argument(param, fields, single=False)
        if ctype in fields:
            names = ", ".join(f"'{field}'" for _, field in fields[ctype])
            condition = (f"~isstruct({name}) || ~isscalar({name}) || "
                         f"~all(isfield({name}, {{{names}}}))")
        elif "[" in param:
            shape = f"isequal(size({name}), [3, 2])" if name == "points" else (
                f"isvector({name}) && numel({name}) == {len(entries)}")
            condition = f"~isnumeric({name}) || ~isreal({name}) || ~({shape})"
        else:
            continue
        lines.extend([f"if {condition}",
                      ("    error('ricemath:fluidnetwork:invalid_input', "
                       f"'Invalid {name} shape or fields.');"), "end"])
    return lines


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Build all outputs in memory without running the library."""
    header = (ROOT / "capi/include/ricemath_fluidnetwork.h").read_text()
    fields = {name: re.findall(r"(double|size_t|int32_t) (\w+);", body)
              for body, name in re.findall(r"typedef struct \{([^}]+)\} (Rm\w+);", header)
              if "*" not in body and "_f32" not in name}
    table, rows, files, bound, skipped = [], [], {}, ["version"], []
    for name, signature in re.findall(r"int32_t rm_fluidnetwork_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name.startswith("error_"):
            continue
        if name not in BOUND:
            skipped.append(name)
            continue
        params = signature.split(", ")
        for single in (False, True):
            code, expressions = adapter(name, params, fields, single=single)
            table.append(code)
        args = [argument(p, fields, single=False)[0] for p in params[:-2]]
        width = re.search(r"\[(\d)\]", params[-2])
        rows.append(f'    {{"{name}", {len(expressions)}, {width[1] if width else 1}, '
                    f'call_{name}, call_{name}_f32}},')
        helptext = [f"function result = {name}({', '.join(args)})",
                    f"% {name.upper()} C library hydraulic calculation.",
                    f"% Usage: result = ricemath.fluidnetwork.{name}({', '.join(args)})"]
        helptext.extend(f"% Input {a}: {UNITS.get(a, 'C header value; SI where dimensional')}."
                        for a in args)
        helptext.extend(["% Output: C out entries in the last dimension; input shape retained.",
                         "% Errors: ricemath:fluidnetwork:<C kind name> with C detail.",
                         f"% {COPYRIGHT}"])
        call = f"result = ricemath_fluidnetwork_call('{name}', {{{', '.join(expressions)}}});"
        helptext.extend(validation(params[:-2], fields))
        helptext.extend([call,
                         "end", ""])
        files[f"+ricemath/+fluidnetwork/{name}.m"] = "\n".join(helptext)
        bound.append(name)
    files["+ricemath/+fluidnetwork/version.m"] = (
        "function result = version()\n% VERSION C library version string.\n"
        "% Usage: result = ricemath.fluidnetwork.version()\n% Output: version text.\n"
        f"% {COPYRIGHT}\nresult = ricemath_fluidnetwork_mex('version');\nend\n")
    files["ricemath_fluidnetwork_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "\n".join(table)
        + "\nstatic const Entry entries[] = {\n" + "\n".join(rows) + "\n};\n")
    files["miss_hit.cfg"] = "enable: false\n"
    return files, bound, skipped


def main() -> int:
    """Write outputs or report changed, missing, and stale generated files."""
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("check", "list", "list-skipped"):
        parser.add_argument("--" + option, action="store_true")
    options = parser.parse_args()
    files, bound, skipped = generate()
    if options.list or options.list_skipped:
        print("\n".join(skipped if options.list_skipped else bound))
        return 0
    paths = {p.relative_to(DEST).as_posix() for p in DEST.rglob("*") if p.is_file()}
    different = False
    for name in sorted(paths | files.keys()):
        path = DEST / name
        old = path.read_bytes().decode("utf-8") if path.is_file() else ""
        new = files.get(name, "")
        if old != new or name not in files:
            different = True
            if options.check:
                print("".join(difflib.unified_diff(
                    old.splitlines(keepends=True), new.splitlines(keepends=True),
                                                 fromfile=name, tofile=name + " (generated)")))
                print(f"generated file mismatch: {name}")
            elif name in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(new.encode("utf-8"))
            else:
                path.unlink()
    return int(options.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
