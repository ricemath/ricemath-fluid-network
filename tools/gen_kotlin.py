"""Write the Kotlin wrapper files and the function block of kotlin/README.md from the Java sources.

Use: python3 tools/gen_kotlin.py [--check]. With --check nothing is written and a difference is an
error.
"""

import importlib.util
import re
import sys
from pathlib import Path
from types import ModuleType
from typing import NamedTuple

JAVA = "java/src/main/java/com/ricemath/fluidnetwork/FluidNetwork.java"
OUT_DIR = "kotlin/src/main/kotlin/com/ricemath/fluidnetwork/kotlin"
PAGE = "kotlin/README.md"
CANON = "docs/pages/functions.md"
CRATE = "src/lib.rs"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.fluidnetwork.kotlin\n"
SIMPLE = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "long[]": "LongArray",
    "double[][]": "Array<DoubleArray>",
    "Uncertain[]": "Array<Uncertain>",
    "Uncertain": "Uncertain",
    "Measured": "Measured",
}
KEYWORDS = {
    "val", "var", "fun", "in", "is", "as", "object", "when", "class", "if", "else", "for",
    "while", "do", "return", "try", "typealias", "interface", "null", "true", "false", "this",
    "super", "throw", "break", "continue", "package",
}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*(?:@\w+\([^)]*\)[^\n]*\n\s*)*"
    r"public static ([\w<>\[\]]+) (\w+)\(([^)]*)\)\s*\{",
    re.DOTALL,
)
RECORD = re.compile(r"public record (\w+)\(")


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str


def parse_java(text: str) -> tuple[list[Method], list[str]]:
    """Give the public static methods and the names of the nested records."""
    records = RECORD.findall(text)
    methods = []
    for doc, ret, name, params in METHOD.findall(text):
        plist = []
        for item in params.replace("\n", " ").split(","):
            if item.strip():
                kind, _, pname = item.strip().rpartition(" ")
                plist.append((kind.strip(), pname))
        methods.append(Method(name, ret, plist, doc))
    return methods, records


def kotlin_type(java: str, records: list[str]) -> str:
    """Give the Kotlin type of a Java type."""
    if java in SIMPLE:
        return SIMPLE[java]
    if java in records:
        return java
    optional = re.fullmatch(r"Optional<(\w+)>", java)
    if optional and optional.group(1) in records:
        return optional.group(1) + "?"
    message = f"unknown Java type {java}"
    raise ValueError(message)


def kname(name: str) -> str:
    """Give a name that Kotlin accepts."""
    return f"`{name}`" if name in KEYWORDS else name


def kdoc(doc: str) -> list[str]:
    """Turn a Javadoc comment into the lines of a KDoc comment."""
    lines = [re.sub(r"^\s*\* ?", "", row).rstrip() for row in doc.strip().split("\n")]
    text = "\n".join(lines).strip()
    text = re.sub(r"\{@code\s+([^}]*)\}", r"`\1`", text)
    text = re.sub(
        r"\{@link\s+([^}]*)\}",
        lambda m: "`" + " ".join(m.group(1).replace("#", "").split()) + "`",
        text,
    )
    return ["/**", *[(" * " + row).rstrip() for row in text.split("\n")], " */"]


def signature(method: Method, records: list[str]) -> str:
    """Give the Kotlin function header of a method."""
    parts = []
    for kind, pname in method.params:
        item = f"{kname(pname)}: {kotlin_type(kind, records)}"
        if pname == "corr":
            item += "? = null"
        parts.append(item)
    ret = kotlin_type(method.ret, records)
    return f"fun {method.name}({', '.join(parts)}): {ret}"


def render_function(method: Method, records: list[str]) -> str:
    """Give the Kotlin source of one wrapper."""
    args = ", ".join(kname(p) for _, p in method.params)
    call = f"FluidNetwork.{method.name}({args})"
    if method.ret.startswith("Optional<"):
        call += ".orElse(null)"
    head = signature(method, records)
    return "\n".join(kdoc(method.doc)) + f"\n{head} = {call}\n"


def render_types(records: list[str]) -> str:
    """Give the source of the file with the type names."""
    rows = [
        HEADER,
        PACKAGE,
        "import com.ricemath.fluidnetwork.FluidNetwork\n",
    ]
    for name in records:
        rows.extend(
            (
                f"/** The record `{name}` of the Java package. */",
                f"typealias {name} = FluidNetwork.{name}\n",
            )
        )
    return "\n".join(rows)


def render_functions(methods: list[Method], records: list[str]) -> str:
    """Give the source of the file with the wrapper functions."""
    rows = [
        HEADER,
        PACKAGE,
        "import com.ricemath.fluidnetwork.FluidNetwork",
        "import com.ricemath.fluidnetwork.Measured",
        "import com.ricemath.fluidnetwork.Uncertain\n",
    ]
    rows += [render_function(m, records) for m in methods]
    return "\n".join(rows)


def group_name(name: str) -> str:
    """Give the name of the function that a method belongs to."""
    for end in ("Propagate", "F32"):
        if name.endswith(end):
            return name[: -len(end)]
    return name


def norm(name: str) -> str:
    """Give a name without case and without underscores."""
    return name.replace("_", "").lower()


def param_docs(doc: str) -> str:
    """Give the inputs of a method with their units, from its Javadoc."""
    found = re.findall(r"@param (\w+) ((?:(?!\n\s*\*\s*@).)*)", doc, re.DOTALL)
    items = []
    for pname, text in found:
        words = " ".join(re.sub(r"\n\s*\*", " ", text).split())
        items.append(f"`{pname}` {words}")
    return "; ".join(items)


def return_doc(doc: str) -> str:
    """Give the result text of a method from its Javadoc."""
    found = re.search(r"@return ((?:(?!\n\s*\*\s*@).)*)", doc, re.DOTALL)
    if not found:
        return ""
    return " ".join(re.sub(r"\n\s*\*", " ", found.group(1)).split())


def clean(text: str) -> str:
    """Give table text with no Javadoc markup and no bar."""
    text = re.sub(r"\{@code\s+([^}]*)\}", r"`\1`", text)
    return re.sub(r"\{@link\s+([^}]*)\}", r"`\1`", text).replace("|", "/")


def forms(members: list[Method]) -> str:
    """Name the forms that a function has."""
    names = []
    for m in members:
        kinds = {kind for kind, _ in m.params}
        if m.name.endswith("Propagate"):
            names.append("array with standard deviations")
        elif "Measured" in kinds:
            names.append("Measured")
        elif "float" in kinds or "float[]" in kinds or m.name.endswith("F32"):
            names.append("Float")
        else:
            names.append("Double")
    return ", ".join(dict.fromkeys(names))


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by function, in the order of the source."""
    groups: dict[str, list[Method]] = {}
    for m in methods:
        groups.setdefault(group_name(m.name), []).append(m)
    return groups


def table_rows(groups: dict[str, list[Method]]) -> list[str]:
    """Give the lines of the table of functions."""
    rows = [
        "| Function | Forms | Inputs with units | Result with unit |",
        "| --- | --- | --- | --- |",
    ]
    for name, members in groups.items():
        base = next(
            (m for m in members if all(k != "Measured" for k, _ in m.params)), members[0]
        )
        rows.append(
            f"| `{name}` | {forms(members)} | {clean(param_docs(base.doc))} "
            f"| {clean(return_doc(base.doc))} |"
        )
    return rows


def load_pages(root: Path) -> ModuleType:
    """Load tools/check_pages.py of the repository."""
    spec = importlib.util.spec_from_file_location("check_pages", root / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        message = "tools/check_pages.py cannot be loaded"
        raise ValueError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def crate_functions(root: Path) -> list[str]:
    """Give the function names of the crate, as tools/check_pages.py does."""
    text = (root / CRATE).read_text(encoding="utf-8")
    return load_pages(root).crate_functions(text)


def canon_paragraphs(root: Path) -> dict[str, str | None]:
    """Give the In plain words paragraph of each function of functions.md."""
    return load_pages(root).sections((root / CANON).read_text(encoding="utf-8"))


def sections_text(root: Path, groups: dict[str, list[Method]], records: list[str]) -> list[str]:
    """Give the section of each crate function and the line of the missing ones."""
    canon = canon_paragraphs(root)
    by_norm = {norm(name): members for name, members in groups.items()}
    rows: list[str] = []
    missing = []
    for func in crate_functions(root):
        members = by_norm.get(norm(func))
        if members is None:
            missing.append(func)
            continue
        sigs = "; ".join(f"`{signature(m, records)}`" for m in members)
        rows += [f"### {func}", "", f"**In plain words:** {canon[func]}", "", f"Kotlin: {sigs}", ""]
    if missing:
        rows += ["Not in this language: " + ", ".join(missing) + ".", ""]
    return rows


def tsv_lines(root: Path) -> list[str]:
    """Give the lines of the list of C functions that the package does not have."""
    path = root / "kotlin/not-in-this-package.tsv"
    if not path.exists():
        return []
    return [x for x in path.read_text(encoding="utf-8").split("\n") if "\t" in x]


def reasons_text(root: Path) -> list[str]:
    """Give the lines of the section for the functions that cannot be called."""
    intro = "These functions of the C library have no Kotlin call in this release. "
    rows = [intro + "Each line gives the reason.", ""]
    for line in tsv_lines(root):
        name, _, reason = line.partition("\t")
        rows.append(f"- `{name}`: {reason}")
    return [*rows, ""]


def page_block(root: Path, groups: dict[str, list[Method]], records: list[str]) -> str:
    """Give the text between the markers of the page."""
    rows = ["## Functions", ""]
    rows += table_rows(groups)
    rows += ["", "### Each function in plain words", ""]
    rows += sections_text(root, groups, records)
    rows += ["## Functions that cannot be called", ""]
    rows += reasons_text(root)
    return "\n".join(rows)


def build(root: Path) -> dict[str, str]:
    """Give the text of each generated file, by path."""
    methods, records = parse_java((root / JAVA).read_text(encoding="utf-8"))
    groups = group_methods(methods)
    out = {
        f"{OUT_DIR}/Types.kt": render_types(records),
        f"{OUT_DIR}/Functions.kt": render_functions(methods, records),
    }
    page = (root / PAGE).read_text(encoding="utf-8")
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest or not tail:
        message = f"{PAGE} has no markers {BEGIN} and {END}"
        raise ValueError(message)
    block = page_block(root, groups, records)
    out[PAGE] = f"{head}{BEGIN}\n{block}\n{END}{tail}"
    return out


def main() -> int:
    """Write the files, or with --check compare them; give the exit code."""
    root = Path.cwd()
    check = "--check" in sys.argv[1:]
    status = 0
    for rel, text in build(root).items():
        path = root / rel
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if check:
            if old != text:
                print(f"gen_kotlin: {rel} differs from the generated text")
                status = 1
        elif old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main())
