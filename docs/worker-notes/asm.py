"""Fill the guide page placeholders (run once from the repository root)."""

import re
import sys

sys.path.insert(0, "tools")
import check_pages as c

PAGE = "docs/guide/numbers-with-an-uncertainty.md"
text = open(PAGE, encoding="utf-8").read()
src = open("tests/uncertainty_guide.rs", encoding="utf-8").read()


def ex(name: str) -> str:
    m = re.search(rf"// example {name} begins\n(.*?)// example {name} ends", src, re.S)
    return m.group(1).rstrip("\n")


outs = dict(zip(("PLAINOUT", "UNCOUT"), sys.argv[1:3]))
text = text.replace("@@LANG@@", c.LANGUAGES).replace("@@FOOTER@@", c.FOOTER)
text = text.replace("@@PLAIN@@", ex("guide_plain")).replace("@@UNC@@", ex("guide_uncertain"))
for k, v in outs.items():
    text = text.replace(f"@@{k}@@", v)
text = text.replace(" It is never smaller than the true one.", "")
open(PAGE, "w", encoding="utf-8").write(text)

README = open("README.md", encoding="utf-8").read()
SEC = """## Numbers with an uncertainty

A plain call takes plain numbers, and it never changes. If you know the standard deviation of each input, call the same
function with the ending `_u` and pass one `Measured::new(value, std_dev)` for each input, in the same order:

```rust
let [h, _] = hazen_williams_loss_u(Measured::new(0.1_f64, 0.005)?, Measured::exact(1000.0), Measured::new(0.3, 0.003)?, Measured::new(130.0, 5.0)?)?;
```

The value of the result has the same bits as the plain result. [The guide](https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the full example, the warnings and the limits of the method.

"""
if "## Numbers with an uncertainty" not in README:
    README = README.replace("## Release notes\n", SEC + "## Release notes\n", 1)
    open("README.md", "w", encoding="utf-8").write(README)
