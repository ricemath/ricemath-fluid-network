"""Add a link to the guide at the end of the uncertainty section of each language page (run once)."""

URL = "https://github.com/ricemath/ricemath-fluid-network/blob/main/docs/guide/numbers-with-an-uncertainty.md"
LINE = f"The guide [Numbers with an uncertainty]({URL}) has a worked example, warnings, unavailable outputs and linked inputs.\n"
FILES = {
    "python/README.md": "## Uncertain inputs",
    "r/README.md": "## Uncertain inputs",
    "java/README.md": "## Measured inputs",
    "wasm/js/README.md": "## Measured inputs",
    "docs/perl.md": "## Measured inputs",
    "docs/matlab.md": "## Measured inputs",
    "fortran/README.md": "## Uncertainty of the results",
    "cobol/README.md": "## Uncertainty of the results",
}
for path, head in FILES.items():
    text = open(path, encoding="utf-8").read()
    if URL in text:
        continue
    at = text.find("\n" + head + "\n")
    if at < 0:
        print("no heading", path)
        continue
    nxt = text.find("\n## ", at + 5)
    nxt = len(text) if nxt < 0 else nxt
    text = text[:nxt].rstrip("\n") + "\n\n" + LINE + text[nxt:]
    open(path, "w", encoding="utf-8").write(text)
