"""Generate MEX adapters and namespace wrappers from the public C header."""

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
    "manning_loss", "hazen_williams_loss_rhw", "darcy_weisbach_loss_cw",
    "inp_length_factor", "inp_diameter_factor",
    "minor_loss", "pipe_loss", "pump_curve_one_point", "pump_curve_three_points", "pump_gain",
    "pump_flow_at_head", "tank_area", "tank_volume", "tank_step", "tank_fill_time",
    "bulk_decay", "wall_rate_first_order", "pipe_travel_time", "pipe_step_outlet_lag",
    "tank_cmix_step", "event_step", "tank_event_time_lin",
}
UNITS = {
    "q": "m^3/s", "flow": "m^3/s", "inflow": "m^3/s", "required": "m^3/s",
    "length": "m", "diameter": "m", "roughness": "m", "level": "m", "head": "m",
    "pressure": "m", "p_min": "m", "p_required": "m", "viscosity": "m^2/s", "dt": "s",
}
SPECIAL = {
    "ldlt_solve": ["a", "b"], "pattern_factor": ["factors", "step", "time"],
    "check_slices": ["net", "work", "heads", "flows"], "gga_solve": ["net", "loss", "options"],
    "curve_tank_volume": ["curve", "level"], "curve_tank_level": ["curve", "volume"],
    "curve_tank_fill_time": ["curve", "level", "inflow"],
    "curve_tank_step": ["curve", "level", "inflow", "dt"],
    "curve_tank_event_time_lin": ["curve", "level", "target", "inflow"],
    "node_mix": ["flows", "concs"],
    "tank_fifo_outflow": ["volumes", "concs", "out_volume"],
    "tank_lifo_outflow": ["volumes", "concs", "out_volume"],
}
HAND = {
    "controls_apply_time": (["elevations", "fixed", "simple", "rules", "previous", "time", "links"],
                            ("result.changed flag and result.links, one [open setting] row per "
                             "link; previous is [] when absent")),
    "controls_apply_pressure": (["elevations", "fixed", "simple", "rules", "heads", "links"],
                                "result.changed flag and result.links"),
    "controls_apply_rules": (["elevations", "fixed", "simple", "rules", "heads", "time", "links"],
                             "result.changed flag and result.next; links is not changed"),
    "inp_times_read": (["text"], "result.duration, hydraulic_step, pattern_step in s"),
    "inp_pattern_read": (["text", "id"], "column of multipliers"),
    "inp_curve_read": (["text", "id"], "N-by-2 matrix of points"),
    "inp_pump_read": (["text", "index"], "struct; found is 0 when the pump is absent"),
    "inp_valve_read": (["text", "index"], "struct; kind 0 PRV, 1 PSV, 2 PBV, 3 FCV, 4 TCV, 5 GPV"),
    "inp_convert_si": (["units", "tables"], ("tables with junctions N-by-2, reservoirs N-by-1, "
                        "tanks N-by-5 and pipes N-by-7, converted to SI")),
}
PAIRED = {"node_mix", "tank_fifo_outflow", "tank_lifo_outflow"}


def network_adapter(fields: dict, suffix: str, scalar: str) -> tuple[list, list]:
    """Build a network from column-major field matrices."""
    lines, cleanup = [], ["    mxFree(scratch.data);"]
    for member, ctype in (("junctions", "RmJunction"), ("fixed", "RmFixedHead"),
                          ("pipes", "RmPipe")):
        lines += [f'    const mxArray *{member} = member_array(args[0], "{member}");',
                  f"    size_t n_{member} = vector_count({member}, {len(fields[ctype])});",
                f"    {ctype}{suffix} *v_{member} = mxCalloc(n_{member} + 1, sizeof(*v_{member}));",
                  f"    for (size_t k = 0; k < n_{member}; ++k) {{"]
        for j, (t, field) in enumerate(fields[ctype]):
            value = f"read_number({member}, k + {j} * n_{member})"
            value = (f"read_{t}({value})" if t != "double" else
                     (f"({scalar}){value}" if suffix else value))
            lines.append(f"        v_{member}[k].{field} = {value};")
        lines.append("    }")
        cleanup.append(f"    mxFree(v_{member});")
    lines += ["    size_t bytes = scratch_bytes(n_junctions + n_fixed + n_pipes);",
              "    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};",
              (f"    RmNetwork{suffix} net = {{{{v_junctions, n_junctions}}, "
              "{v_fixed, n_fixed}, {v_pipes, n_pipes}, scratch};")]
    return lines, cleanup


def slice_result(name: str) -> list[str]:
    """Return buffer columns or the scalar output."""
    if name == "check_slices":
        return ["    *result = mxCreateDoubleMatrix(0, 1, mxREAL);"]
    if name == "curve_tank_event_time_lin":
        return ["    *result = mxCreateDoubleMatrix(1, 2, mxREAL);",
                "    ((double *)mxGetData(*result))[0] = (double)out[0];",
                "    ((double *)mxGetData(*result))[1] = (double)out[1];"]
    if name not in {"ldlt_solve", "gga_solve"}:
        return ["    *result = mxCreateDoubleScalar((double)out);"]
    buffers = {"a": ("v0", "n0"), "b": ("v1", "n1")} if name == "ldlt_solve" else {
        "heads": ("heads", "n_junctions"), "flows": ("flows", "n_pipes")}
    names = [*buffers, *([] if name == "ldlt_solve" else ["iterations", "change"])]
    lines = ["    const char *names[] = {" + ", ".join(f'"{n}"' for n in names) + "};",
             f"    *result = mxCreateStructMatrix(1, 1, {len(names)}, names);"]
    for field, (value, count) in buffers.items():
        lines += [f"    mxArray *{field}_out = mxCreateDoubleMatrix((mwSize){count}, 1, mxREAL);",
                  f"    for (size_t k = 0; k < {count}; ++k) {{",
                  f"        ((double *)mxGetData({field}_out))[k] = (double){value}[k];", "    }"]
    for field in names:
        value = f"{field}_out" if field in buffers else (
            f"mxCreateDoubleScalar((double)stats.{field})")
        lines.append(f'    mxSetField(*result, 0, "{field}", {value});')
    return lines


def special_adapter(name: str, fields: dict, *, single: bool) -> str:
    """Emit typed slice adapters, keeping all numeric storage caller owned."""
    suffix, scalar = ("_f32", "float") if single else ("", "double")
    lines = [f"static int32_t slice_{name}{suffix}(const mxArray **args,",
             "    mxArray **result, RmFluidnetworkErrorDetail *detail) {"]
    calls, cleanup = [], []
    width = 2 if name.startswith("curve_tank_") else 1
    if name in {"check_slices", "gga_solve"}:
        net_lines, cleanup = network_adapter(fields, suffix, scalar)
        lines += net_lines
        calls = ["net"]
    for i in {"check_slices": range(1, 4), "gga_solve": [], "ldlt_solve": [0, 1],
              "node_mix": [0, 1], "tank_fifo_outflow": [0, 1],
              "tank_lifo_outflow": [0, 1]}.get(name, [0]):
        lines += [f"    size_t n{i} = vector_count(args[{i}], {width});",
                  f"    {scalar} *v{i} = mxCalloc(n{i} * {width} + 1, sizeof({scalar}));",
                  f"    for (size_t k = 0; k < n{i} * {width}; ++k) {{",
                  f"        v{i}[k] = ({scalar})read_number(args[{i}], "
                  + (f"k / 2 + (k % 2) * n{i}" if width == 2 else "k") + ");", "    }"]
        cleanup.append(f"    mxFree(v{i});")
        if name in PAIRED and i == 1:
            lines.append("    if (n1 != n0) { bad_input(); }")
            calls.insert(len(calls) - 2 + 1, f"v{i}")
            continue
        calls += [f"(const {scalar} (*)[2])v{i}" if width == 2 else f"v{i}", f"n{i}"]
    if name == "ldlt_solve":
        lines += ["    size_t bytes = scratch_bytes(n0 + n1);",
                  "    RmSlice_u8 scratch = {mxCalloc(bytes, 1), bytes};"]
        calls.append("scratch")
        cleanup.append("    mxFree(scratch.data);")
    elif name == "gga_solve":
        lines += [(f"    RmOptions{suffix} options = {{({scalar})"
                   'scalar_number(member_array(args[2], "tolerance")), '
                   'read_size_t(scalar_number(member_array(args[2], "max_iterations"))) };'),
                  "    size_t nw = 0;",
                  "    int32_t code = rm_fluidnetwork_work_len(n_junctions, n_pipes, &nw, detail);",
                  "    if (code != 0) { return code; }",
                  f"    {scalar} *work = mxCalloc(nw + 1, sizeof(*work));",
                  f"    {scalar} *heads = mxCalloc(n_junctions + 1, sizeof(*heads));",
                  f"    {scalar} *flows = mxCalloc(n_pipes + 1, sizeof(*flows));",
                  f"    RmStats{suffix} stats = {{0}};",
                  "    mxArray *guard = mxDuplicateArray(args[1]);"]
        calls += [f"loss_callback{suffix}", "guard", "options", "work", "nw",
                  "heads", "n_junctions", "flows", "n_pipes", "&stats"]
        cleanup += ["    mxFree(work); mxFree(heads); mxFree(flows); mxDestroyArray(guard);"]
    elif name != "check_slices":
        first = 2 if name in PAIRED else 1
        calls += [f"({scalar})scalar_number(args[{i}])" for i in range(first, len(SPECIAL[name]))]
        lines.append(f"    {scalar} out{'[2]' if name == 'curve_tank_event_time_lin' else ''} = "
                     + ("{0};" if name == "curve_tank_event_time_lin" else "0;"))
        calls.append("&out")
    calls.append("detail")
    lines.append(f"    int32_t status = rm_fluidnetwork_{name}{suffix}({', '.join(calls)});")
    code = "\n".join(lines + slice_result(name) + cleanup + ["    return status;", "}"])
    casts = r"\(double\)(?=read_number|scalar_|out|v[01]\[|heads\[|flows\[|stats.change)"
    return code if single else re.sub(casts, "", code)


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


def output_call(payload: str) -> list[str]:
    """Call the helper with one output, or with ``[result, err]``."""
    return [
        "if nargout > 1",
        f"    [result, err] = ricemath_fluidnetwork_call({payload});",
        "else",
        f"    result = ricemath_fluidnetwork_call({payload});",
        "end",
    ]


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


def measured_table() -> str:
    """List each propagate export with its input names, taken from the C source macro."""
    source = (ROOT / "capi/src/uncertain.rs").read_text()
    rows = []
    pattern = (r'propagate!\("[^"]*", rm_fluidnetwork_(\w+)_propagate, \w+, (\d+), (\d+), '
               r'\[([^\]]*)\]')
    for plain, count, outputs, names in re.findall(pattern, source):
        label = " ".join(n.strip().strip('"') for n in names.split(","))
        rows.append(f'    {{"{plain}", "{label}", {count}, {outputs}, '
                    f"rm_fluidnetwork_{plain}_propagate, rm_fluidnetwork_{plain}_propagate_f32}},")
    return ("/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
            "static const MeasuredEntry measured_entries[] = {\n" + "\n".join(rows) + "\n};\n")


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Build all outputs in memory without running the library."""
    header = (ROOT / "capi/include/ricemath_fluidnetwork.h").read_text()
    fields = {name: re.findall(r"(double|size_t|int32_t) (\w+);", body)
              for body, name in re.findall(r"typedef struct \{([^}]+)\} (Rm\w+);", header)
              if "*" not in body and "_f32" not in name}
    table, rows, files, bound, skipped = [], [], {}, ["version"], []
    exports = set(re.findall(r"int32_t rm_fluidnetwork_(\w+)\(", header))
    for name, signature in re.findall(r"int32_t rm_fluidnetwork_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name.startswith("error_") or name in SPECIAL:
            continue
        if name in HAND:
            args, output = HAND[name]
            lines = [f"function [result, err] = {name}({', '.join(args)})",
                     (f"% {name.upper()} C library call on text or tables, "
                      "in the units of the file."),
                     f"% Usage: result = ricemath.fluidnetwork.{name}({', '.join(args)})",
                     f"% Output: {output}.",
                     "% Errors: one output throws ricemath:fluidnetwork:<C kind>.",
                     "% Two outputs return [] and err. Single inputs give single numbers.",
                     f"% {COPYRIGHT}"]
            lines.extend(output_call(f"'{name}', {{{', '.join(args)}}}, true"))
            lines.extend(["end", ""])
            files[f"+ricemath/+fluidnetwork/{name}.m"] = "\n".join(lines)
            bound.append(name)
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
        helptext = [f"function [result, err] = {name}({', '.join(args)})",
                    f"% {name.upper()} C library hydraulic calculation.",
                    f"% Usage: result = ricemath.fluidnetwork.{name}({', '.join(args)})"]
        helptext.extend(f"% Input {a}: {UNITS.get(a, 'C header value; SI where dimensional')}."
                        for a in args)
        helptext.extend(["% Output: C out entries in the last dimension; input shape retained.",
                         "% Errors: one output throws ricemath:fluidnetwork:<C kind>.",
                         "% Two outputs return [] and err, with the set detail fields.",
                         f"% {COPYRIGHT}"])
        helptext.extend(validation(params[:-2], fields))
        helptext.extend(output_call(f"'{name}', {{{', '.join(expressions)}}}"))
        helptext.extend(["end", ""])
        files[f"+ricemath/+fluidnetwork/{name}.m"] = "\n".join(helptext)
        bound.append(name)
    special_rows = []
    for name, args in SPECIAL.items():
        if name not in exports or name + "_f32" not in exports:
            skipped.append(name)
            continue
        table.extend(special_adapter(name, fields, single=single) for single in (False, True))
        special_rows.append(f'    {{"{name}", {len(args)}, slice_{name}, slice_{name}_f32}},')
        special = [
            f"function [result, err] = {name}({', '.join(args)})",
            f"% {name.upper()} Slice/buffer call in SI units; real vectors or N-by-field matrices.",
            "% Network: junctions [elevation demand], fixed [head], pipes in C field order.",
            "% Node and callback indices are zero based. Loss returns two real scalars [h, slope].",
            "% Buffers: columns in result.a/b or result.heads/flows; stats: iterations/change.",
            "% Errors: one output throws ricemath:fluidnetwork:<C kind>.",
            "% Two outputs return [] and err. Callback errors keep their identifier.",
            f"% {COPYRIGHT}",
        ]
        special.extend(output_call(f"'{name}', {{{', '.join(args)}}}, true"))
        special.extend(["end", ""])
        files[f"+ricemath/+fluidnetwork/{name}.m"] = "\n".join(special)
        bound.append(name)
    files["+ricemath/+fluidnetwork/version.m"] = (
        "function [result, err] = version()\n% VERSION C library version string.\n"
        "% Usage: result = ricemath.fluidnetwork.version()\n% Output: version text. err is empty.\n"
        f"% {COPYRIGHT}\nresult = ricemath_fluidnetwork_mex('version');\nerr = [];\nend\n")
    files["ricemath_fluidnetwork_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "\n".join(table)
        + "\nstatic const SliceEntry slice_entries[] = {\n" + "\n".join(special_rows) + "\n};\n"
        + "\nstatic const Entry entries[] = {\n" + "\n".join(rows) + "\n};\n")
    files["ricemath_fluidnetwork_mex_measured.h"] = measured_table()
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
        names = skipped if options.list_skipped else bound
        if names:
            print("\n".join(names))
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
