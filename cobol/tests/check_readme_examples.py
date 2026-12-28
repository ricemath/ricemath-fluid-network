"""Build and run the two COBOL examples of cobol/README.md; compare each output with the page."""

import asyncio
import locale
import re
import subprocess
import sys
import tempfile
from pathlib import Path

LIB = "target/release/libricemath_fluid_network_capi.a"


async def _run(command: list[str]) -> bytes:
    """Capture a command without a shell and fail on a nonzero exit status."""
    process = await asyncio.create_subprocess_exec(
        *command, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
    )
    stdout, stderr = await process.communicate()
    if process.returncode:
        raise subprocess.CalledProcessError(process.returncode, command, stdout, stderr)
    return stdout


def main() -> int:
    """Give 0 when each program prints the output that the page shows."""
    text = Path("cobol/README.md").read_text(encoding="utf-8")
    codes = re.findall(r"```cobol\n(       IDENTIFICATION.*?)```", text, re.DOTALL)
    outs = re.findall(r"```text\n(.*?)```", text, re.DOTALL)
    if len(codes) != 2 or len(outs) != 2:
        print("FAIL: the page must hold two programs and two outputs")
        return 1
    with tempfile.TemporaryDirectory() as tmp:
        for n, (code, want) in enumerate(zip(codes, outs, strict=True)):
            src = Path(tmp) / f"ex{n}.cob"
            exe = Path(tmp) / f"ex{n}"
            src.write_text(code, encoding="utf-8")
            cmd = ["cobc", "-x", "-fstatic-call", "-I", "cobol/copybooks", "-o", str(exe)]
            cmd += [str(src), LIB, "-ldl", "-lpthread", "-lm"]
            asyncio.run(_run(cmd))
            got = asyncio.run(_run([str(exe)])).decode(locale.getencoding())
            got = got.replace("\r\n", "\n").replace("\r", "\n")
            if got.strip() != want.strip():
                print(f"FAIL: example {n + 1} prints\n{got}")
                return 1
    print("cobol README examples: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
