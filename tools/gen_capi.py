"""Generate the C99 ABI header from the fixed Rust export syntax."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = Path("capi/include/ricemath_fluidnetwork.h")
PRIMITIVES = {"f64": "double", "f32": "float", "usize": "size_t", "u8": "uint8_t",
              "i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "i64": "int64_t",
              "c_char": "char", "c_void": "void"}


def require(pattern: str, text: str, item: str = "item") -> re.Match[str]:
    """Match a complete fixed-form item, or report it without skipping."""
    match = re.fullmatch(pattern, text.strip(), re.DOTALL)
    if match is None:
        message = f"cannot read {item}: {text}"
        raise ValueError(message)
    return match


class Header:
    """Resolve Rust ABI types and emit dependency-ordered C typedefs."""

    def __init__(self, source: str) -> None:
        """Read both mirror invocations and explicit repr(C) structs."""
        self.structs: dict[str, tuple[bool, str]] = {}
        self.names: set[str] = set()
        self.lines: list[str] = []
        self.active: set[str] = set()
        self.types: dict[str, str] = {}
        items = [require(r"mirror!\((.*)\);", line)[1] for line in source.splitlines()
                 if line.lstrip().startswith("mirror!")]
        for tail in source.split("#[repr(C)]")[1:]:
            if tail.lstrip().startswith("#[derive") and "pub struct $" in tail.split("}")[0]:
                continue  # The mirror macro template is instantiated by the lines above.
            item = require(r"(?:#\[[^\]]+\]\s*)*pub struct (\w+(?:<T>)?)\s*\{([^}]*?)\}.*",
                           tail)
            items.append(f"{item[1]} {{ {item[2]} }}")
        for item in items:
            match = require(r"(\w+)(<T>)?\s*\{(.*?)\s*\}", item)
            name = match[1]
            if name in self.structs:
                message = f"duplicate name: {name}"
                raise ValueError(message)
            self.structs[name] = (bool(match[2]), match[3])

    def add(self, name: str, line: str) -> None:
        """Emit an item exactly once across the header namespace."""
        if name in self.names:
            message = f"duplicate name: {name}"
            raise ValueError(message)
        self.names.add(name)
        self.lines.append(line)

    def structure(self, rust: str) -> str:
        """Instantiate a known struct, emitting its dependencies first."""
        match = require(r"(\w+)(?:<(.*)>)?", rust)
        base, argument = match[1], match[2]
        if base not in self.structs or self.structs[base][0] != bool(argument):
            message = f"unknown type: {rust}"
            raise ValueError(message)
        suffix = {"f64": "", "f32": "_f32"}.get(argument, f"_{argument}")
        name = base + (suffix if argument else "")
        name = name.replace("<", "_").replace(">", "")
        if name in self.active:
            message = f"recursive struct: {rust}"
            raise ValueError(message)
        if name in self.names and self.types.get(name) != rust:
            message = f"duplicate name: {name} ({rust})"
            raise ValueError(message)
        if name not in self.names:
            self.active.add(name)
            body = re.sub(r"///[^\n]*", "", self.structs[base][1])
            fields = []
            seen = set()
            for field in body.split(","):
                if not field.strip():
                    continue
                part = require(r"(?:pub\s+)?(\w+):\s*(.+)", field, base)
                if part[1] in seen:
                    message = f"duplicate field: {base}.{part[1]}"
                    raise ValueError(message)
                seen.add(part[1])
                ty = re.sub(r"\bT\b", argument or "T", part[2])
                fields.append(self.declare(ty, part[1]) + ";")
            if not fields:
                message = f"empty struct: {base}"
                raise ValueError(message)
            self.add(name, f"typedef struct {{ {' '.join(fields)} }} {name};")
            self.types[name] = rust
            self.active.remove(name)
        return name

    def declare(self, rust: str, name: str) -> str:
        """Translate pointers, arrays and nullable C callbacks without flattening arrays."""
        rust = rust.strip()
        if rust.startswith(("*mut ", "*const ")):
            pointer = require(r"\*(mut|const) (.*)", rust)
            inner = pointer[2].strip()
            declarator = f"(*{name})" if inner.startswith("[") else f"*{name}"
            result = self.declare(inner, declarator)
            return ("const " if pointer[1] == "const" else "") + result
        if rust.startswith("["):
            array = require(r"\[(.*);\s*(\d+)\]", rust)
            return self.declare(array[1], f"{name}[{array[2]}]")
        if rust.startswith("Option<"):
            callback = require(r'Option<unsafe extern "C" fn\((.*)\)>', rust)
            args = [self.declare(ty, "") for ty in callback[1].split(",")]
            return f"void (*{name})({', '.join(args)})"
        ctype = PRIMITIVES.get(rust)
        if ctype is None:
            ctype = self.structure(rust)
        return f"{ctype} {name}".rstrip()


def abi_kinds(header: Header, source: str) -> dict[str, str]:
    """Validate every type arm, including kinds unused by current exports."""
    abi = source.split("macro_rules! abi {", 1)[1].split("\n}", 1)[0]
    kinds = {}
    for line in abi.splitlines():
        if "$t:ty" not in line:
            continue
        arm = require(r"\((\w+), \$t:ty\) => \{ (.*?) \};", line)
        if arm[1] in kinds:
            message = f"duplicate kind: {arm[1]}"
            raise ValueError(message)
        kinds[arm[1]] = arm[2]
        for precision in ("f64", "f32"):
            header.declare(arm[2].replace("$t", precision), "")
    return kinds


def exports(header: Header, source: str) -> list[tuple[str, str]]:
    """Read every export line and fixed function, rejecting malformed items."""
    kinds = abi_kinds(header, source)
    declarations = []
    for raw in source.splitlines():
        line = raw.lstrip()
        if not line.startswith("export!"):
            continue
        match = require(r'export!\("([^"\n]*)", (\w+), (\w+), \(([^)]*)\),.*', line)
        for precision, name in zip(("f64", "f32"), (match[2], match[3]), strict=True):
            args = []
            for parameter in match[4].split(","):
                part = require(r"(\w+): (\w+)", parameter)
                if part[2] not in kinds:
                    message = f"unknown kind: {part[2]} in {name}"
                    raise ValueError(message)
                args.append(header.declare(kinds[part[2]].replace("$t", precision), part[1]))
            args.append("RmFluidnetworkErrorDetail *detail")
            comment = f"/* {match[1]} */ " if precision == "f64" else ""
            declarations.append((name, f"{comment}int32_t {name}({', '.join(args)});"))
    for tail in source.split('pub extern "C" fn ')[1:]:
        match = require(r"(\w+)\(([^)]*)\) -> ([^{]+)\{.*", tail)
        if match[1].startswith("rm_fluid_network_"):
            continue  # declared in the optional uncertainty header
        args = [header.declare(part[2], part[1]) for item in match[2].split(",")
                if item.strip() for part in (require(r"(\w+): (.+)", item),)]
        declaration = header.declare(match[3], f"{match[1]}({', '.join(args) or 'void'})")
        declarations.append((match[1], declaration + ";"))
    return declarations


def generate(source: str) -> str:
    """Build the complete header from source before the Rust test module."""
    source = source.split("#[cfg(test)]", 1)[0]
    header = Header(source)
    for line in source.splitlines():
        if line.startswith("pub const RM_FLUIDNETWORK_"):
            match = require(r"pub const (\w+): (i32|u32) = (\d+);", line)
            header.add(match[1], f"#define {match[1]} {match[3]}")
    for name, (generic, _) in header.structs.items():
        for suffix in ("<f64>", "<f32>") if generic else ("",):
            header.structure(name + suffix)
    declarations = exports(header, source)
    for name, line in declarations:
        header.add(name, line)
    return "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_FLUIDNETWORK_H", "#define RICEMATH_FLUIDNETWORK_H",
        "#include <stddef.h>", "#include <stdint.h>",
        "#ifdef __cplusplus", 'extern "C" {', "#endif",
        "/* Code: low byte is the kind; upper bits encode argument position plus one.",
        " * Kinds: OK, INVALID_INPUT, SINGULAR, NO_CONVERGENCE, NO_VALUE, PARSE,",
        " * NULL_POINTER, PANIC, UNKNOWN_ERROR (see constants below).",
        " * RmFluidnetworkErrorDetail is optional caller-owned storage; set marks numeric fields.",
        " * Error texts cross only through detail. Success zeros detail after writing outputs;",
        " * failure leaves outputs unchanged, except scratch and documented work buffers.",
        " * Pointers must be aligned, valid and disjoint, including non-null empty slices. */",
        *header.lines, "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def main() -> int:
    """Write the header, or compare it without writing in check mode."""
    if sys.argv[1:] not in ([], ["--check"]):
        print("usage: python3 -I tools/gen_capi.py [--check]", file=sys.stderr)
        return 2
    try:
        output = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
        path = ROOT / HEADER
        if sys.argv[1:]:
            if not path.exists() or path.read_bytes() != output.encode("utf-8"):
                print(f"not current: {HEADER}", file=sys.stderr)
                return 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(output, encoding="utf-8")
    except (ValueError, OSError, IndexError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
