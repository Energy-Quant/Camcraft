"""Offline A/B demonstration: two post/CPS pairs, one synthetic AC table path.

Usage: python3 compare_sweep.py BEFORE_DIR AFTER_DIR [--json]
Each directory contains a post executable and its matching hnc848d.cps.
No machine connection. Temporary listings must be comments only.
"""

import json
import math
from pathlib import Path
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
MACHINE = HERE / "review.mch"
ANGLES = (80, 0, -150)


def reference(x):
    # The demo tip is level with the pivot. Y is monotone on each side
    # of C = -90 deg, the only stationary point on the entire path.
    amplitude = x * math.cos(math.radians(8))

    def y(c):
        return -amplitude * math.sin(math.radians(c))

    ends = [y(c) for c in ANGLES]
    probes = ends + [y((a + b) / 2) for a, b in zip(ANGLES, ANGLES[1:])]
    return {
        "endpoints_mm": max(ends) - min(ends),
        "with_midpoints_mm": max(probes) - min(probes),
        "sweep_mm": y(-90) - min(ends),
    }


def measure(pair, src, dst):
    cmd = [pair / "post", "--machine", MACHINE, pair / "hnc848d.cps", src, dst]
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    data = dst.read_bytes() if dst.exists() else None
    if data is not None and (not data or not all(s.startswith(b";@ ") for s in data.splitlines())):
        raise RuntimeError("Expected only marked offline review comments")
    return {"exit": result.returncode, "listing": data is not None,
            "stderr": result.stderr.strip()}, data


def compare(before, after):
    fixture = (HERE / "sweep.cnc").read_text(encoding="ascii")
    sections = fixture.split("SECTION IMU-AC\n")
    expected = (
        "Rapid X 225000 Y 0 Z 80000 A 8000 B 0 C 80000\n"
        "Feed X 225000 Y 0 Z 80000 A 8000 B 0 C 0 F 120000\n"
        "Feed X 225000 Y 0 Z 80000 A 8000 B 0 C -150000 F 120000\nENDSECTION\n"
    )
    if len(sections) != 2 or sections[1] != expected:
        raise ValueError("The analytic reference requires the original sweep.cnc poses")
    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        for x in (225, 220):
            src = Path(tmp) / f"x{x}.cnc"
            src.write_text(fixture.replace("X 225000", f"X {x * 1000}"), encoding="ascii")
            old, a = measure(before, src, src.with_suffix(".before.txt"))
            new, b = measure(after, src, src.with_suffix(".after.txt"))
            moves = [s for s in (a or b"").decode("ascii").splitlines()
                     if s.startswith((";@ G00 ", ";@ G01 "))]
            wanted = [f";@ G00 X{x} Y0 Z80 A8 C80",
                      f";@ G01 X{x} Y0 Z80 A8 C0 F120",
                      f";@ G01 X{x} Y0 Z80 A8 C-150 F120"]
            if old["exit"] != 0 or moves != wanted:
                raise RuntimeError(f"Unexpected baseline at X{x}: {old}, {moves}")
            spans = reference(x)
            row = {"x_mm": x, **spans, "before": old, "after": new, "moves": moves}
            if spans["sweep_mm"] > 440:
                start = "Y RTCP span: upper bound "
                end = " mm exceeds stroke 440 mm between moves 2 and 3"
                reason = new["stderr"]
                if new["exit"] != 1 or b is not None or start not in reason or end not in reason:
                    raise RuntimeError(f"Expected a Y sweep refusal and no file: {new}")
                upper = float(reason.split(start, 1)[1].split(end, 1)[0])
                # Two interval ends, each padded by <= 0.001001 mm, then printed.
                if not spans["sweep_mm"] <= upper <= spans["sweep_mm"] + 0.002003:
                    raise RuntimeError(f"Unexpected sweep bound: {upper}")
                row["upper_mm"] = upper
            elif new["exit"] != 0 or a != b:
                raise RuntimeError(f"Control listing changed at X{x}: {new}")
            row["byte_identical"] = a == b
            cases.append(row)
    return cases


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4) or (len(sys.argv) == 4 and sys.argv[3] != "--json"):
        sys.exit(__doc__)
    results = compare(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
    if len(sys.argv) == 4:
        print(json.dumps(results, indent=2))
    else:
        print("Offline XYZAC review / Y stroke 440 mm / no NC")
        for case in results:
            print("X{x_mm} mm: endpoints {endpoints_mm:.3f}, with midpoints "
                  "{with_midpoints_mm:.3f}, full sweep {sweep_mm:.3f} mm".format(**case))
            print("  Before: listing. After:", "byte-identical listing" if case["byte_identical"]
                  else case["after"]["stderr"] + " (no listing)")
