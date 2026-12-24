"""Add the Uncertain form line to each function section of functions.md (run once)."""

import re

P = "docs/pages/functions.md"
text = open(P, encoding="utf-8").read()
G = " See [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)."


def u(name: str, lims: str, corners: str, jumps: str) -> str:
    return (
        f"**Uncertain form:** `{name}_u` takes one `Measured` for each input, in the same order. "
        f"Limits that give a `near_limit` warning: {lims}. "
        f"Corners (a warning, and the larger +/- is given): {corners}. "
        f"Jumps (an output is unavailable): {jumps}.{G}"
    )


W = "within 2 standard deviations of"
D = {
    "hazen_williams_resistance": u("hazen_williams_resistance", f"`length`, `diameter` or `c` {W} 0", "none", "none"),
    "hazen_williams_loss": u("hazen_williams_loss", f"`length`, `diameter` or `c` {W} 0", "`q` near 0", f"the slope output when `q` is {W} 0; the loss is still given"),
    "reynolds": u("reynolds", f"`diameter` or `viscosity` {W} 0", "`q` near 0 (the absolute value)", "none"),
    "darcy_friction_factor": u("darcy_friction_factor", f"`re` or the relative roughness {W} the edge of its range", "`re` near 2000 and near 4000, where the formula changes", "none"),
    "darcy_weisbach_loss": u("darcy_weisbach_loss", f"`length`, `diameter`, `viscosity` or `roughness` {W} the edge of its range", "the Reynolds number near 2000 and near 4000", "none"),
    "manning_loss": u("manning_loss", f"`length`, `diameter` or `n` {W} 0", "`q` near 0", f"the slope output when `q` is {W} 0"),
    "minor_loss": u("minor_loss", f"`diameter` or `k` {W} 0", "`q` near 0", "none"),
    "pump_curve_one_point": u("pump_curve_one_point", f"`flow` or `head` {W} 0", "none", "none"),
    "emitter_flow": u("emitter_flow", f"`coefficient` or `exponent` {W} the edge of its range", "`pressure` near 0", "the slope output near zero pressure; the flow is still given"),
    "pressure_demand": u("pressure_demand", f"`required`, `exponent` or the gap between `p_required` and `p_min` {W} the edge of its range", "`pressure` near `p_min` and near `p_required`", "none"),
    "pump_gain": "**Uncertain form:** the Rust library has no `_u` form of `pump_gain` in this release. It takes plain numbers only." + G,
}
PLAIN = "**Uncertain form:** none. This function takes plain numbers only."

out = []
for part in re.split(r"(?m)^(?=### )", text):
    m = re.match(r"### (\w+)", part)
    if m and "**Uncertain form:**" not in part:
        line = D.get(m.group(1), PLAIN)
        if "**It fails when:**" in part:
            part = part.replace("**It fails when:**", line + "\n\n**It fails when:**", 1)
        else:
            i = part.find("\n## ")
            if i < 0:
                part = part.rstrip("\n") + "\n\n" + line + "\n\n"
            else:
                part = part[:i].rstrip("\n") + "\n\n" + line + "\n" + part[i:]
    out.append(part)
text = "".join(out)
text = text.replace(
    "see `java/README.md`.\n",
    "see `java/README.md`.\n\nThe guide [Numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) has a worked "
    "example, the warnings, the unavailable outputs and the linked inputs.\n",
    1,
)
open(P, "w", encoding="utf-8").write(text)
