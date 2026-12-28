"""Write the Swift wrapper files and the function block of swift/README.md from the C headers.

Use: python3 tools/gen_swift.py [--check]. With --check nothing is written and a difference is an
error.
"""

import importlib.util
import re
import sys
from pathlib import Path
from types import ModuleType
from typing import NamedTuple

HEADERS = (
    "capi/include/ricemath_fluidnetwork.h",
    "capi/include/ricemath_fluid_network_uncertain.h",
)
OUT_DIR = "swift/Sources/RiceMathFluidNetwork"
PAGE = "swift/README.md"
TSV = "swift/not-in-this-package.tsv"
CANON = "docs/pages/functions.md"
CRATE = "src/lib.rs"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
REAL = {"double": "Double", "float": "Float"}
SCALAR = {**REAL, "size_t": "Int", "int32_t": "Int32"}
MEASURED = {"rm_measured": "Measured", "rm_measured_f32": "MeasuredF32"}
RESULTS = {
    "rm_measured_out": "Uncertain",
    "rm_measured_out_f32": "UncertainF32",
    "rm_fluid_network_result2": "Uncertain2",
    "rm_fluid_network_result2_f32": "Uncertain2F32",
    "rm_fluid_network_result3": "Uncertain3",
    "rm_fluid_network_result3_f32": "Uncertain3F32",
}
TANKS = {"RmTank": "Tank", "RmTank_f32": "TankF32"}
OUT_NAMES = {"out", "out_len", "count"}
KEYWORDS = {"in", "is", "as", "default", "where", "repeat", "func", "let", "var", "init", "self"}
DECL = re.compile(r"(int32_t |const char \*)(rm_\w+)\(")
ARR = re.compile(r"^(const )?(\w+) \(\*(\w+)\)((?:\[\d+\])+)$")
PTR = re.compile(r"^(const )?(\w+) \*(\w+)$")
VAL = re.compile(r"^(\w+) (\w+)$")
IO = re.compile(r"Inputs: (\d+); outputs: (\d+)")


class UnsupportedError(Exception):
    """Mark a function that this release does not wrap; the text is the reason."""


class Param(NamedTuple):
    """One parameter of a C function."""

    kind: str
    const: bool
    ctype: str
    name: str
    dims: tuple[int, ...]


class Decl(NamedTuple):
    """One function of a C header."""

    name: str
    ret: str
    params: list[Param]
    doc: str


class Wrapped(NamedTuple):
    """The Swift source of one wrapper and its facts for the page."""

    text: str
    base: str
    form: str
    sig: str


def split_params(text: str) -> list[str]:
    """Split a parameter list at the commas outside of brackets."""
    parts, depth, current = [], 0, ""
    for ch in text:
        depth += ch in "(["
        depth -= ch in ")]"
        if ch == "," and depth == 0:
            parts.append(current.strip())
            current = ""
        else:
            current += ch
    if current.strip():
        parts.append(current.strip())
    return parts


def parse_param(text: str) -> Param:
    """Give the parameter that a C parameter text declares."""
    text = " ".join(text.split())
    found = ARR.match(text)
    if found:
        dims = tuple(int(x) for x in re.findall(r"\d+", found.group(4)))
        return Param("arr", bool(found.group(1)), found.group(2), found.group(3), dims)
    found = PTR.match(text)
    if found:
        return Param("ptr", bool(found.group(1)), found.group(2), found.group(3), ())
    found = VAL.match(text)
    if found:
        return Param("val", const=False, ctype=found.group(1), name=found.group(2), dims=())
    return Param("other", const=False, ctype=text, name="other", dims=())


def balanced(text: str, start: int) -> int:
    """Give the index of the bracket that closes the one before start."""
    depth = 1
    for i in range(start, len(text)):
        depth += text[i] == "("
        depth -= text[i] == ")"
        if depth == 0:
            return i
    message = "unbalanced bracket in a header"
    raise ValueError(message)


def parse_header(text: str) -> list[Decl]:
    """Give the functions that a header declares, in order."""
    found = []
    for m in DECL.finditer(text):
        end = balanced(text, m.end())
        before = text[: m.start()].rstrip()
        doc = ""
        if before.endswith("*/"):
            doc = before[before.rfind("/*") + 2 : -2]
        params = [parse_param(p) for p in split_params(text[m.end() : end])]
        found.append(Decl(m.group(2), m.group(1).strip(), params, " ".join(doc.split())))
    return found


def camel(name: str) -> str:
    """Give the lower camel case of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(x[:1].upper() + x[1:] for x in rest)


def norm(name: str) -> str:
    """Give a name without case and without underscores."""
    return name.replace("_", "").lower()


def split_name(name: str) -> tuple[str, str, bool]:
    """Give the base name, the form (plain, u or prop) and the f32 flag of a C name."""
    base = re.sub(r"^rm_fluid_?network_", "", name)
    form = "plain"
    if base.endswith("_u"):
        base, form = base[:-2], "u"
    f32 = base.endswith("_f32")
    if f32:
        base = base[:-4]
    if base.endswith("_propagate"):
        base, form = base[: -len("_propagate")], "prop"
    return base, form, f32


def tuple_type(swift: str, dims: tuple[int, ...]) -> str:
    """Give the Swift tuple type of an array with dimensions."""
    if not dims:
        return swift
    inner = tuple_type(swift, dims[1:])
    return "(" + ", ".join([inner] * dims[0]) + ")"


def escape(name: str) -> str:
    """Give a Swift name that is not a keyword."""
    return f"`{name}`" if name in KEYWORDS else name


class Body:
    """Collect the pieces of one wrapper while its parameters are read."""

    def __init__(self) -> None:
        """Start with no piece."""
        self.sig: list[str] = []
        self.pre: list[str] = []
        self.wraps: list[str] = []
        self.args: list[str] = []
        self.ret = "Void"
        self.post: list[str] = []


def length_param(params: list[Param], p: Param) -> str | None:
    """Give the name of the length parameter of an array parameter."""
    names = {q.name for q in params}
    for cand in (f"{p.name}_len", "len"):
        if cand in names:
            return cand
    return None


def add_array(body: Body, params: list[Param], p: Param, pos: int) -> str | None:
    """Read an array input; give the name of the length parameter that it uses."""
    kind = REAL.get(p.ctype) or ("UInt8" if p.ctype == "uint8_t" else None)
    if kind is None or not p.const:
        message = f"it takes an array of the C type {p.ctype} that this release does not wrap"
        raise UnsupportedError(message)
    lname = length_param(params, p)
    name = escape(camel(p.name))
    elem = 1
    for dim in p.dims:
        elem *= dim
    swift_arg = f"{name}Bytes" if p.ctype == "uint8_t" else name
    if p.ctype == "uint8_t":
        body.sig.append(f"_ {name}: String")
        body.pre.append(f"let {swift_arg} = Array({name}.utf8)")
    else:
        body.sig.append(f"_ {name}: [{kind}]")
    if lname is None and not p.dims:
        message = f"the array {p.name} has no length argument"
        raise UnsupportedError(message)
    if lname is None:
        body.pre.append(guard(f"{swift_arg}.count == {elem}", pos, str(elem), swift_arg, p.name))
    elif p.dims:
        cond = f"{swift_arg}.count % {elem} == 0"
        body.pre.append(guard(cond, pos, str(elem), swift_arg, p.name))
    body.wraps.append(f"withBase({swift_arg}) {{ {name}P in")
    pointer = f"{name}P"
    if p.dims:
        tup = tuple_type(kind, p.dims)
        pointer = f"UnsafeRawPointer({name}P).assumingMemoryBound(to: {tup}.self)"
    body.args.append(pointer)
    return lname


def add_length(body: Body, params: list[Param], lname: str, pos: int) -> None:
    """Add the length argument of the array that owns it."""
    owners = [p for p in params if p.kind in ("ptr", "arr") and length_param(params, p) == lname]
    first = owners[0]
    first_name = escape(camel(first.name))
    first_arg = f"{first_name}Bytes" if first.ctype == "uint8_t" else first_name
    elem = 1
    for dim in first.dims:
        elem *= dim
    body.args.append(f"{first_arg}.count / {elem}" if first.dims else f"{first_arg}.count")
    for other in owners[1:]:
        arg = escape(camel(other.name))
        cond = f"{arg}.count == {first_arg}.count"
        body.pre.append(guard(cond, pos, f"{first_arg}.count", arg, other.name))


def add_input(body: Body, params: list[Param], i: int) -> None:
    """Read one input parameter into the body."""
    p = params[i]
    name = escape(camel(p.name))
    if p.kind == "val" and p.ctype in SCALAR:
        body.sig.append(f"_ {name}: {SCALAR[p.ctype]}")
        body.args.append(name)
    elif p.kind == "val" and p.ctype in MEASURED:
        body.sig.append(f"_ {name}: {MEASURED[p.ctype]}")
        body.args.append(f"{name}.c")
    elif p.kind == "ptr" and p.ctype in TANKS and p.const:
        body.sig.append(f"_ {name}: {TANKS[p.ctype]}")
        body.pre.append(f"var {name}C = {name}.c")
        body.args.append(f"&{name}C")
    elif p.kind in ("ptr", "arr") and p.const:
        add_array(body, params, p, i + 1)
    elif p.kind in ("ptr", "arr"):
        message = f"it changes the buffer {p.name} of the caller, which this release does not wrap"
        raise UnsupportedError(message)
    else:
        message = f"it takes the C type {p.ctype} that this release does not wrap"
        raise UnsupportedError(message)


def add_output(body: Body, outs: list[Param]) -> None:
    """Read the output parameters into the body."""
    names = [p.name for p in outs]
    if names == ["out"]:
        add_single_out(body, outs[0])
    elif names == ["out", "out_len", "count"]:
        add_variable_out(body, outs[0])
    else:
        message = "its result is not a value that this release wraps"
        raise UnsupportedError(message)


def add_single_out(body: Body, p: Param) -> None:
    """Read one result parameter."""
    if p.kind == "ptr" and p.ctype in RESULTS:
        body.pre.append(f"var out = {p.ctype}()")
        body.args.append("&out")
        body.ret = RESULTS[p.ctype]
        body.post.append(f"return {body.ret}(out)")
    elif p.kind == "ptr" and p.ctype in SCALAR:
        body.pre.append(f"var out: {SCALAR[p.ctype]} = 0")
        body.args.append("&out")
        body.ret = SCALAR[p.ctype]
        body.post.append("return out")
    elif p.kind == "arr" and p.ctype in REAL:
        count = p.dims[0]
        body.pre.append(f"var out = [{REAL[p.ctype]}](repeating: 0, count: {count})")
        body.wraps.append("out.withUnsafeMutableBytes { outP in")
        tup = tuple_type(REAL[p.ctype], p.dims)
        body.args.append(f"outP.baseAddress!.assumingMemoryBound(to: {tup}.self)")
        body.ret = f"[{REAL[p.ctype]}]"
        body.post.append("return out")
    else:
        message = f"it returns the C type {p.ctype} that this release does not wrap"
        raise UnsupportedError(message)


def add_variable_out(body: Body, p: Param) -> None:
    """Read a result array whose size the caller gives."""
    kind = REAL.get(p.ctype)
    if kind is None:
        message = f"it returns the C type {p.ctype} that this release does not wrap"
        raise UnsupportedError(message)
    elem = p.dims[0] if p.dims else 1
    body.sig.append("capacity: Int")
    body.pre.append(f"var out = [{kind}](repeating: 0, count: max(capacity, 1) * {elem})")
    body.pre.append("var count = 0")
    body.wraps.append("out.withUnsafeMutableBytes { outP in")
    pointer = "outP.baseAddress!"
    if p.dims:
        pointer += f".assumingMemoryBound(to: {tuple_type(kind, p.dims)}.self)"
    else:
        pointer += f".assumingMemoryBound(to: {kind}.self)"
    body.args.extend([pointer, "capacity", "&count"])
    body.ret = f"[{kind}]"
    body.post.append(f"return Array(out.prefix(min(count, capacity) * {elem}))")


def guard(cond: str, pos: int, expected: str, found: str, field: str) -> str:
    """Give the Swift guard line that throws a length error."""
    call = f'lengthError({pos}, expected: {expected}, found: {found}.count, field: "{field}")'
    return f"guard {cond} else {{ throw {call} }}"


def nest(wraps: list[str], call: str, depth: int) -> list[str]:
    """Give the lines of nested closures around a call."""
    pad = "    " * depth
    if not wraps:
        return [pad + call]
    return [pad + wraps[0], *nest(wraps[1:], call, depth + 1), pad + "}"]


def render_body(name: str, c_name: str, body: Body, doc: str) -> str:
    """Give the Swift source of one wrapper."""
    ret = f" -> {body.ret}" if body.ret != "Void" else ""
    call = f"{c_name}({', '.join([*body.args, '&detail'])})"
    lines = [f"/// {doc.replace('*/', '')}" if doc else f"/// The C function `{c_name}`."]
    lines.append(f"public func {name}({', '.join(body.sig)}) throws{ret} {{")
    lines += [f"    {x}" for x in body.pre]
    lines.append("    var detail = RmFluidnetworkErrorDetail()")
    inner = nest(body.wraps, call, 1)
    inner[0] = "    let code: Int32 = " + inner[0].lstrip()
    lines += inner
    lines.append("    try check(code, detail)")
    lines += [f"    {x}" for x in body.post]
    lines.append("}\n")
    return "\n".join(lines)


def swift_name(base: str, body: Body, *, f32: bool) -> str:
    """Give the Swift name of a wrapper; a wrapper with no real type gets the suffix F32."""
    name = escape(camel(base))
    typed = any(("Float" in s or "F32" in s) for s in body.sig)
    if f32 and not typed:
        return f"{name}F32"
    return name


def wrap_plain(d: Decl) -> Wrapped:
    """Wrap a function that has an error detail argument and plain or measured values."""
    base, form, f32 = split_name(d.name)
    params = d.params[:-1]
    outs = [p for p in params if p.name in OUT_NAMES]
    ins = [p for p in params if p.name not in OUT_NAMES]
    body = Body()
    used = {length_param(ins, p) for p in ins if p.kind in ("ptr", "arr") and p.ctype != "RmTank"}
    for i, p in enumerate(ins):
        if p.name in used and p.kind == "val":
            add_length(body, ins, p.name, i + 1)
        else:
            add_input(body, ins, i)
    if not outs:
        message = "it has no result that this release wraps"
        raise UnsupportedError(message)
    add_output(body, outs)
    name = swift_name(base, body, f32=f32)
    text = render_body(name, d.name, body, d.doc)
    ret = f" -> {body.ret}" if body.ret != "Void" else ""
    form_name = ("Float " if f32 else "") + ("Measured" if form == "u" else "")
    sig = f"{name}({', '.join(body.sig)}) throws{ret}"
    return Wrapped(text, base, form_name.strip() or "Double", sig)


def wrap_nodetail(d: Decl) -> Wrapped:
    """Wrap a function that has no error detail and gives a text or a code."""
    base = re.sub(r"^rm_fluid_?network_", "", d.name)
    sig, args = [], []
    for p in d.params:
        if p.kind == "val" and p.ctype in SCALAR:
            sig.append(f"_ {camel(p.name)}: {SCALAR[p.ctype]}")
            args.append(camel(p.name))
        elif p.ctype != "void":
            message = f"it takes the C type {p.ctype} that this release does not wrap"
            raise UnsupportedError(message)
    call = f"{d.name}({', '.join(args)})"
    ret = "String" if d.ret == "const char *" else "Int32"
    value = f"String(cString: {call})" if ret == "String" else call
    name = camel(base)
    doc = d.doc or f"The C function `{d.name}`."
    text = f"/// {doc}\npublic func {name}({', '.join(sig)}) -> {ret} {{\n    {value}\n}}\n"
    return Wrapped(text, base, "Double", f"{name}({', '.join(sig)}) -> {ret}")


def wrap_propagate(d: Decl) -> Wrapped:
    """Wrap a propagate function over arrays with standard deviations."""
    base, _, f32 = split_name(d.name)
    found = IO.search(d.doc)
    if found is None:
        message = "its header comment has no input and output count"
        raise UnsupportedError(message)
    inputs, outputs = found.group(1), found.group(2)
    real = "Float" if f32 else "Double"
    name = camel(base) + "Propagate"
    sig = (
        f"values: [{real}], stdDevs: [{real}], corr: [{real}]? = nil, "
        f"withGradient: Bool = false"
    )
    text = (
        f"/// {d.doc.replace('*/', '')}\n"
        f"public func {name}({sig}) throws -> Propagation<{real}> {{\n"
        f"    try propagateCall(inputs: {inputs}, outputs: {outputs}, values: values,\n"
        f"                      stdDevs: stdDevs, corr: corr, withGradient: withGradient) {{\n"
        f"        {d.name}($0, $1, $2, $3, $4, $5, $6, $7)\n"
        f"    }}\n}}\n"
    )
    return Wrapped(text, base, ("Float " if f32 else "") + "array with standard deviations",
                   f"{name}({sig}) throws -> Propagation<{real}>")


def wrap(d: Decl) -> Wrapped:
    """Wrap one C function or raise UnsupportedError."""
    _, form, _ = split_name(d.name)
    if not d.params or d.params[-1].name != "detail":
        return wrap_nodetail(d)
    if form == "prop":
        return wrap_propagate(d)
    return wrap_plain(d)


def read_decls(root: Path) -> list[Decl]:
    """Give the functions of all headers."""
    found: list[Decl] = []
    for rel in HEADERS:
        found += parse_header((root / rel).read_text(encoding="utf-8"))
    return found


def classify(decls: list[Decl]) -> tuple[list[tuple[Decl, Wrapped]], list[tuple[Decl, str]]]:
    """Split the functions into wrapped ones and ones with a reason."""
    good, bad = [], []
    docs = {d.name: d.doc for d in decls}
    for item in decls:
        d = item
        if not d.doc and d.name.endswith("_f32"):
            d = d._replace(doc=docs.get(d.name[:-4], ""))
        try:
            good.append((d, wrap(d)))
        except UnsupportedError as err:
            bad.append((d, str(err)))
    return good, bad


BASE_SUPPORT = """
import CRiceMathFluidNetwork

/// The kind of an error of the library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case singular = 2
    case noConvergence = 3
    case noValue = 4
    case parse = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
}

/// The error that a call throws when the library rejects it.
public struct FluidNetworkError: Error, Sendable {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The place of the faulty argument, counted from 1, or 0.
    public let argumentPosition: Int
    /// A count that the library expected, when it gives one.
    public let expected: Int?
    /// A count that the library found, when it gives one.
    public let found: Int?
    /// An index, when the library gives one.
    public let index: Int?
    /// A value that the library expected, when it gives one.
    public let expectedValue: Double?
    /// A value that the library found, when it gives one.
    public let foundValue: Double?
    /// The name of the field of the error.
    public let field: String
    /// The reason of the error.
    public let reason: String
}

/// The result of a call with arrays of values and standard deviations.
public struct Propagation<T: Sendable>: Sendable {
    /// The values of the outputs.
    public let values: [T]
    /// The standard deviations of the outputs.
    public let stdDevs: [T]
    /// The note of each output; 0 means no note.
    public let notes: [Int32]
    /// The gradient, one row for each output, when it was asked for.
    public let gradient: [T]?
}

func textOf<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmFluidnetworkErrorDetail) throws {
    if code == 0 { return }
    let set = detail.set
    throw FluidNetworkError(
        kind: ErrorKind(rawValue: code & 0xff) ?? .unknownError,
        argumentPosition: Int(code >> 8),
        expected: set & 1 != 0 ? Int(clamping: detail.expected) : nil,
        found: set & 2 != 0 ? Int(clamping: detail.found) : nil,
        index: set & 4 != 0 ? Int(clamping: detail.index) : nil,
        expectedValue: set & 8 != 0 ? detail.expected_value : nil,
        foundValue: set & 16 != 0 ? detail.found_value : nil,
        field: textOf(detail.field),
        reason: textOf(detail.reason))
}

func lengthError(_ position: Int, expected: Int, found: Int, field: String) -> FluidNetworkError {
    FluidNetworkError(
        kind: .invalidInput, argumentPosition: position, expected: expected, found: found,
        index: nil, expectedValue: nil, foundValue: nil, field: field,
        reason: "the array has the wrong length")
}

func withBase<T, R>(_ array: [T], _ body: (UnsafePointer<T>) -> R) -> R {
    array.withUnsafeBufferPointer { buffer in
        body(buffer.baseAddress ?? UnsafePointer<T>(bitPattern: MemoryLayout<T>.alignment)!)
    }
}

typealias PropagateCall<T> = (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
    UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>?,
    UnsafeMutablePointer<RmFluidnetworkErrorDetail>) -> Int32

func propagateCall<T: BinaryFloatingPoint & Sendable>(
    inputs: Int, outputs: Int, values: [T], stdDevs: [T], corr: [T]?, withGradient: Bool,
    call: PropagateCall<T>
) throws -> Propagation<T> {
    guard values.count == inputs else {
        throw lengthError(1, expected: inputs, found: values.count, field: "values")
    }
    guard stdDevs.count == inputs else {
        throw lengthError(2, expected: inputs, found: stdDevs.count, field: "stdDevs")
    }
    if let corr, corr.count != inputs * inputs {
        throw lengthError(3, expected: inputs * inputs, found: corr.count, field: "corr")
    }
    var outValues = [T](repeating: 0, count: outputs)
    var outStd = [T](repeating: 0, count: outputs)
    var notes = [Int32](repeating: 0, count: outputs)
    var grad = [T](repeating: 0, count: withGradient ? outputs * inputs : 1)
    var detail = RmFluidnetworkErrorDetail()
    let hasCorr = corr != nil
    let code: Int32 = withBase(values) { v in
        withBase(stdDevs) { s in
            withBase(corr ?? []) { c in
                outValues.withUnsafeMutableBufferPointer { ov in
                    outStd.withUnsafeMutableBufferPointer { os in
                        notes.withUnsafeMutableBufferPointer { on in
                            grad.withUnsafeMutableBufferPointer { g in
                                call(v, s, hasCorr ? c : nil, ov.baseAddress!, os.baseAddress!,
                                     on.baseAddress!, withGradient ? g.baseAddress : nil, &detail)
                            }
                        }
                    }
                }
            }
        }
    }
    try check(code, detail)
    return Propagation(
        values: outValues, stdDevs: outStd, notes: notes, gradient: withGradient ? grad : nil)
}
"""

TYPES = """
/// A value with its standard deviation.
public struct Measured@S: Sendable, Equatable {
    /// The value.
    public var value: @T
    /// The standard deviation.
    public var stdDev: @T

    /// Make a value with a standard deviation.
    public init(value: @T, stdDev: @T) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: @M { @M(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
public struct Uncertain@S: Sendable, Equatable {
    /// The value.
    public let value: @T
    /// The standard deviation.
    public let stdDev: @T
    /// The note: 0 means nothing to report; read `noteText` for the others.
    public let note: Int32

    init(_ c: @O) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// The text of the note.
    public var noteText: String { String(cString: rm_fluid_network_note_text(note)) }
}

/// A pair of results with their standard deviations.
public struct Uncertain2@S: Sendable, Equatable {
    /// The first result.
    public let first: Uncertain@S
    /// The second result.
    public let second: Uncertain@S

    init(_ c: @R2) {
        first = Uncertain@S(c.first)
        second = Uncertain@S(c.second)
    }
}

/// Three results with their standard deviations.
public struct Uncertain3@S: Sendable, Equatable {
    /// The first result.
    public let first: Uncertain@S
    /// The second result.
    public let second: Uncertain@S
    /// The third result.
    public let third: Uncertain@S

    init(_ c: @R3) {
        first = Uncertain@S(c.first)
        second = Uncertain@S(c.second)
        third = Uncertain@S(c.third)
    }
}

/// A tank with a round section.
public struct Tank@S: Sendable, Equatable {
    /// The elevation of the tank floor.
    public var elevation: @T
    /// The water level at the start.
    public var initLevel: @T
    /// The lowest water level.
    public var minLevel: @T
    /// The highest water level.
    public var maxLevel: @T
    /// The diameter of the tank.
    public var diameter: @T

    /// Make a tank.
    public init(elevation: @T, initLevel: @T, minLevel: @T, maxLevel: @T, diameter: @T) {
        self.elevation = elevation
        self.initLevel = initLevel
        self.minLevel = minLevel
        self.maxLevel = maxLevel
        self.diameter = diameter
    }

    var c: @K {
        @K(elevation: elevation, init_level: initLevel, min_level: minLevel,
           max_level: maxLevel, diameter: diameter)
    }
}
"""


def support() -> str:
    """Give the text of the support file of the Swift package."""
    text = BASE_SUPPORT
    for real, suffix, c_suffix in (("Double", "", ""), ("Float", "F32", "_f32")):
        text += (
            TYPES.replace("@S", suffix)
            .replace("@T", real)
            .replace("@M", "rm_measured" + c_suffix)
            .replace("@O", "rm_measured_out" + c_suffix)
            .replace("@R2", "rm_fluid_network_result2" + c_suffix)
            .replace("@R3", "rm_fluid_network_result3" + c_suffix)
            .replace("@K", "RmTank" + c_suffix)
        )
    return text


def render_files(good: list[tuple[Decl, Wrapped]]) -> dict[str, str]:
    """Give the text of each Swift source file."""
    head = HEADER + "\nimport CRiceMathFluidNetwork\n\n"
    groups: dict[str, list[str]] = {"Plain": [], "Measured": [], "Propagate": []}
    for d, w in good:
        form = split_name(d.name)[1]
        key = {"plain": "Plain", "u": "Measured", "prop": "Propagate"}[form]
        groups[key].append(w.text)
    out = {f"{OUT_DIR}/Support.swift": HEADER + support()}
    for key, items in groups.items():
        out[f"{OUT_DIR}/{key}.swift"] = head + "\n".join(items)
    return out


def load_pages(root: Path) -> ModuleType:
    """Load tools/check_pages.py of the repository."""
    spec = importlib.util.spec_from_file_location("check_pages", root / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        message = "tools/check_pages.py cannot be loaded"
        raise ValueError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def first_sentence(text: str) -> str:
    """Give the first sentence of a text, without a bar."""
    text = " ".join(text.split()).replace("|", "/")
    head = text.split(". ")[0]
    return head.rstrip(".")


def canon_facts(root: Path) -> dict[str, tuple[str, str]]:
    """Give the inputs text and the result text of each function of functions.md."""
    text = (root / CANON).read_text(encoding="utf-8")
    facts = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, body = part.partition("\n")
        name = norm(title.strip().strip("`").split("(")[0].strip("` "))
        items = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n)+)", body)
        rows = []
        for line in (items.group(1).splitlines() if items else []):
            m = re.match(r"- `(\w+)`: (.*)", line)
            if m:
                rows.append(f"`{camel(m.group(1))}` {first_sentence(m.group(2))}")
        result = re.search(r"\*\*Result:\*\* (.*)", body)
        facts[name] = ("; ".join(rows), first_sentence(result.group(1)) if result else "")
    return facts


def table_rows(root: Path, groups: dict[str, list[Wrapped]]) -> list[str]:
    """Give the lines of the table of functions."""
    facts = canon_facts(root)
    rows = [
        "| Function | Forms | Inputs with units | Result with unit |",
        "| --- | --- | --- | --- |",
    ]
    for base, members in groups.items():
        forms = list(dict.fromkeys(m.form for m in members))
        inputs, result = facts.get(norm(base), ("", ""))
        rows.append(f"| `{camel(base)}` | {', '.join(forms)} | {inputs} | {result} |")
    return rows


def sections_text(root: Path, groups: dict[str, list[Wrapped]]) -> list[str]:
    """Give the section of each crate function and the line of the missing ones."""
    pages = load_pages(root)
    funcs = pages.crate_functions((root / CRATE).read_text(encoding="utf-8"))
    canon = pages.sections((root / CANON).read_text(encoding="utf-8"))
    by_norm = {norm(b): m for b, m in groups.items()}
    rows: list[str] = []
    missing = []
    for func in funcs:
        members = by_norm.get(norm(func))
        if members is None:
            missing.append(func)
            continue
        sigs = "; ".join(f"`func {m.sig}`" for m in members)
        rows += [f"### {func}", "", f"**In plain words:** {canon[func]}", "", f"Swift: {sigs}", ""]
    if missing:
        rows += ["Not in this language: " + ", ".join(missing) + ".", ""]
    return rows


def tsv_text(bad: list[tuple[Decl, str]]) -> str:
    """Give the text of the list of C functions that the package does not wrap."""
    return "".join(f"{d.name}\t{reason}\n" for d, reason in bad)


def page_block(root: Path, good: list[tuple[Decl, Wrapped]], bad: list[tuple[Decl, str]]) -> str:
    """Give the text between the markers of the page."""
    groups: dict[str, list[Wrapped]] = {}
    for _, w in good:
        groups.setdefault(w.base, []).append(w)
    rows = ["## Functions", ""]
    rows += table_rows(root, groups)
    rows += ["", "### Each function in plain words", ""]
    rows += sections_text(root, groups)
    rows += ["## Functions that cannot be called", ""]
    intro = "These functions of the C library have no Swift call in this release. "
    rows += [intro + "Each line gives the reason.", ""]
    rows += [f"- `{d.name}`: {reason}" for d, reason in bad]
    return "\n".join([*rows, ""])


def build(root: Path) -> dict[str, str]:
    """Give the text of each generated file, by path."""
    good, bad = classify(read_decls(root))
    out = render_files(good)
    out[TSV] = tsv_text(bad)
    page = (root / PAGE).read_text(encoding="utf-8")
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest or not tail:
        message = f"{PAGE} has no markers {BEGIN} and {END}"
        raise ValueError(message)
    out[PAGE] = f"{head}{BEGIN}\n{page_block(root, good, bad)}\n{END}{tail}"
    return out


def main() -> int:
    """Write the files, or with --check compare them; give the exit code."""
    root = Path.cwd()
    check = "--check" in sys.argv[1:]
    status = 0
    for rel, text in build(root).items():
        path = root / rel
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old == text:
            continue
        if check:
            sys.stderr.write(f"{rel} differs from the generator output\n")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
