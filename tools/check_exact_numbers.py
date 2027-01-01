# Exact numbers stay fractions; cited marks measurements, exact-ok marks limits or constant tables.
"""Check Rust decimal tokens without rounding their decimal values."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

TOKEN = re.compile(
    r"(?P<block>/\*)|(?P<comment>//[^\n]*)|"
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")|'
    r'(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")|'
    r"(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')|"
    r"(?P<word>[A-Za-z_]\w*)|(?P<base>0[xob][\w]*)|"
    r"(?P<number>[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[A-Za-z][A-Za-z0-9_]*)?)|"
    r"(?P<other>[\s\S])"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")
ROOT = Path(__file__).resolve().parent.parent


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def hidden_end(match: re.Match[str], text: str) -> int:
    """Return the end of a comment or quoted token."""
    if match.lastgroup == "block":
        return block_end(text, match.start())
    if match.group("raw") is not None:
        closing = '"' + match.group("hashes")
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    return match.end()


def rust_code(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and quoted text, preserving columns and line numbers."""
    pieces = []
    comments: dict[int, str] = {}
    position = 0
    line = 1
    hidden = {"block", "comment", "raw", "string", "char"}
    while position < len(text):
        match = TOKEN.match(text, position)
        assert match is not None
        end = hidden_end(match, text)
        token = text[position:end]
        if match.lastgroup == "comment":
            comments[line] = token[2:].strip()
        if match.lastgroup in hidden or match.group("raw") is not None:
            pieces.append(re.sub(r"[^\n]", " ", token))
        else:
            pieces.append(token)
        line += token.count("\n")
        position = end
    return "".join(pieces), comments


def decimal_value(literal: str) -> Fraction | None:
    """Read decimal float tokens exactly, excluding integer and base tokens."""
    if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
        return None
    floating_suffix = literal.endswith(("f32", "f64"))
    value = literal[:-3] if floating_suffix else literal
    value = value.replace("_", "")
    if not floating_suffix and not any(char in value for char in ".eE"):
        return None
    return Fraction(value)


def line_literals(line: str) -> list[str]:
    """Return decimal tokens on a code line, excluding tuple field indexes."""
    literals = []
    for match in TOKEN.finditer(line):
        if match.lastgroup != "number":
            continue
        prefix = line[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        literal = match.group()
        if decimal_value(literal) is not None:
            literals.append(literal)
    return literals


def line_marks(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Update block marks and return line permission and any malformed mark."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), None
    kind, begin, reason = match.groups()
    if not reason.strip():
        return bool(active), f"mark {kind}{begin or ''}: requires text"
    if begin:
        active.add(kind)
    return True, None


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal tokens before unit tests."""
    code, comments = rust_code(text)
    errors = []
    active: set[str] = set()
    for number, line in enumerate(code.splitlines(), start=1):
        if line.strip() == "#[cfg(test)]":
            break
        allowed, error = line_marks(comments.get(number, ""), active)
        if error:
            errors.append(f"{path}:{number}: {error}")
        for literal in line_literals(line):
            value = decimal_value(literal)
            assert value is not None
            denominator = value.denominator
            if not allowed and denominator & (denominator - 1):
                errors.append(
                    f"{path}:{number}: literal {literal} is not exact; use a fraction or mark"
                )
    return errors


def self_test() -> None:
    """Exercise every required passing and failing form using in-memory text."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'3'; b'1'; '\\u{0031}'; '\\x31'; '\\''",
        'br##"0.1 \\" // cited:"##; c"0.2"; b"0.3"',
        '"escaped \\" 0.1"; 0.5',
        "1..=2; 1_u32; 1usize; 0xF_f32",
        "/*\n#[cfg(test)]\n*/ 0.5",
    )
    fails = (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:",
        "// cited-begin:", "// cited-begin: x\n// cited-end\n0.1",
        "0.1; // note: cited: x", "// exact-ok-begin:",
        "// exact-ok-begin: x\n// exact-ok-end\n0.1",
        '"// cited: x"; 0.1', "/* // cited: x */ 0.1",
        'r#"// cited: x"#; 0.1', '"#[cfg(test)]";\n0.1',
        "/*\n#[cfg(test)]\n*/ 0.1", "fn f<'a>() { let x = 0.1; }",
    )
    for text in passes:
        assert not check_text(text, "case.rs"), (text, check_text(text, "case.rs"))
    for text in fails:
        assert check_text(text, "case.rs"), text
    rejected = "0.3333333333333333"
    expected = f"case.rs:2: literal {rejected} is not exact; use a fraction or mark"
    assert check_text(f"fn f() {{\n{rejected};\n}}", "case.rs") == [expected]
    assert not check_text("fn f() {\n1.0 / 3.0;\n}", "case.rs")
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each path in the scope, reporting missing or unreadable files."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry:
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main(argv: list[str]) -> int:
    """Run the in-memory self-test or check the repository scope."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    if argv:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(ROOT)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
