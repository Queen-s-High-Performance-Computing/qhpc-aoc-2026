import argparse
from itertools import combinations
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("input_file", type=Path)

args = parser.parse_args()

with args.input_file.open("r", encoding="utf-8") as f:
    forest = f.read()

lines = forest.splitlines()
pts = {(r, c) for r, line in enumerate(lines) for c, ch in enumerate(line) if ch == "#"}

# Treat every pair of # as one side of a square, rotate that side 90° both ways,
# and check whether the other two corners are # too.
square = 0
for (r1, c1), (r2, c2) in combinations(pts, 2):
    dr, dc = r2 - r1, c2 - c1
    for sr, sc in ((-dc, dr), (dc, -dr)):
        if (r1 + sr, c1 + sc) in pts and (r2 + sr, c2 + sc) in pts:
            square += 1

print(square // 4)  # each square is found once per side
