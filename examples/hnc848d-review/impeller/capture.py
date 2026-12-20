"""Offline test fixture for CamCraft's HNC review sample; no machine interface."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from wheel import raised, routes

EXAMPLE = Path(__file__).resolve().parents[1]
HEADER = """; HSMW-CNC v1
PARAM OriginX 0
PARAM OriginY 0
PARAM OriginZ 0
PARAM WorkOffset 1
PARAM Coolant off
PARAM SpindleSpeed 6000
PARAM ToolDiameter 6
TOOL 1 Ball-6
SECTION OFFLINE
"""


def records():
    for stage, blade, points in routes():
        yield stage, blade, 'link', raised(points[0])
        for p in points:
            yield stage, blade, 'cut', p
        yield stage, blade, 'lift', raised(points[-1])


def capture(post, out):
    labels, poses, lines = [], [], []
    for i, (phase, b, kind, p) in enumerate(records()):
        xyzac = [round(t*1000) for t in p]
        x, y, z, a, c = xyzac
        words = f'X {x} Y {y} Z {z} A {a} B 0 C {c}'
        lines.append('Feed '+words+' F 480000' if i else 'Rapid '+words)
        poses.append([t/1000 for t in xyzac])
        labels.append([phase, b, kind])
    with tempfile.TemporaryDirectory() as work:
        src, dst = Path(work)/'part.cnc', Path(work)/'part.review.txt'
        src.write_text(HEADER+'\n'.join(lines)+'\nENDSECTION\n')
        subprocess.run([post, '--machine', EXAMPLE/'review.mch', EXAMPLE/'hnc848d.cps', src, dst],
                       timeout=240, check=True)
        listing = dst.read_text()
    text = listing.splitlines()
    if not (text[0].startswith(';@ OFFLINE REVIEW ONLY / NOT NC') and text[-1] == ';@ M30'
            and all(s.startswith(';@ ') for s in text)):
        raise ValueError('Not an offline review')
    posted = []
    for i, (p, line) in enumerate(zip(poses, text[8:-4], strict=True)):
        cmd, *words = line[3:].split()
        if cmd != ('G01' if i else 'G00') or ''.join(k[0] for k in words) != ('XYZACF' if i else 'XYZAC'):
            raise ValueError(f'Unexpected motion at {i}')
        q = [float(w[1:]) for w in words]
        if q != (p+[480] if i else p):
            raise ValueError(f'Post mismatch at {i}: {p} vs {q}')
        posted.append(q[:5])
    out.mkdir(exist_ok=False)
    (out/'posted.json').write_text(json.dumps(posted, allow_nan=False, separators=(',', ':')))
    (out/'labels.json').write_text(json.dumps(labels, separators=(',', ':')))
    (out/'impeller.review.txt').write_text(listing)
    print(len(posted), 'review poses, including every feed and link')


if __name__ == '__main__':
    capture(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
