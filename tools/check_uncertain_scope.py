"""Check that each function that the scope page names as in scope has a C uncertainty form.

The scope page is docs/uncertainty-scope.md. The C header is
capi/include/ricemath_fluid_network_uncertain.h. A function is covered when the header
declares rm_fluidnetwork_<name>_propagate (and _f32) and rm_fluid_network_<name>_u (and _f32_u).
Optional arguments: the page and the header, for a test.
Standard library only. Exit 1 with the missing names when a form is absent.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROW = re.compile(r"^\| `([A-Za-z0-9_]+)` \| in scope \|", re.MULTILINE)


def missing(page: str, header: str) -> list[str]:
    """Return the forms that the header lacks for the functions in scope."""
    names = ROW.findall(page)
    out = []
    for name in names:
        forms = (
            f"rm_fluidnetwork_{name}_propagate(",
            f"rm_fluidnetwork_{name}_propagate_f32(",
            f"rm_fluid_network_{name}_u(",
            f"rm_fluid_network_{name}_f32_u(",
        )
        out.extend(f"{name}: {form}" for form in forms if form not in header)
    return out if names else ["no function in scope found in the page"]


def main() -> int:
    """Read both files from the repository and report."""
    args = sys.argv[1:] or [
        str(ROOT / "docs/uncertainty-scope.md"),
        str(ROOT / "capi/include/ricemath_fluid_network_uncertain.h"),
    ]
    page = Path(args[0]).read_text(encoding="utf-8")
    header = Path(args[1]).read_text(encoding="utf-8")
    lost = missing(page, header)
    for line in lost:
        print(f"missing C form: {line}", file=sys.stderr)
    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main())
