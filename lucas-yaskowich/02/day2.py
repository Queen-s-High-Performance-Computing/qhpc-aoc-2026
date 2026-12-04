import argparse
from pathlib import Path

parser = argparse.ArgumentParser(description="Process")
parser.add_argument("input_file", type=Path)

args = parser.parse_args()

with args.input_file.open("r", encoding="utf-8") as f:
    ins = f.read()

ins = "".join(ins.split())

cur_in = ""
distance = 0
cur_col = "r"
add = 0

lst = ["r", "o", "y", "g", "b", "v"]


new = ""

new = sorted(ins, key=lambda c: -lst.index(c) % 6)

while len(new) > 0:
    cur_in = new[0]
    
    # this is the distance between the current square and the next square of the instruction col
    add = lst.index(cur_in) - lst.index(cur_col)
    if add <= 0:
        add += 6

    # use the current instruction to move to the next square of that colour
    distance += add

    cur_col = cur_in
    new = new[1::] # remove the first element

print(distance)

