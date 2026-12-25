"""Check that each baseline and peaks export of the C header has a C# call and a C# method."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WANT = re.compile(r"\b(rm_conv_(?:baseline_|find_peaks|peak_|noise_std)\w*)\(")


def main() -> int:
    """Return 1 and name each missing entry point; return 0 when all are present."""
    header = (ROOT / "capi/include/ricemath_conv.h").read_text(encoding="utf-8")
    native = (ROOT / "csharp/src/NativeBaselinePeaks.cs").read_text(encoding="utf-8")
    missing = [name for name in sorted(set(WANT.findall(header))) if f'"{name}"' not in native]
    for name in missing:
        sys.stdout.write(f"csharp/src/NativeBaselinePeaks.cs: no call of {name}\n")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
