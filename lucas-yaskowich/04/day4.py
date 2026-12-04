import argparse
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("input_file", type=Path)

args = parser.parse_args()

with args.input_file.open("r", encoding="utf-8") as f:
    ins = f.read()

lines = ["".join(ins.split())]

def instructions_for(line: str) -> int:
    # try only one instruction, then two, then three
    for i in range(1, len(line) + 1):
        # every column r (positions r, r+i, r+2i, ...) must agree on at most one non-? letter
        if all(len(set(line[r::i]) - {"?"}) <= 1 for r in range(i)):
            return i


    print("no code found for :" + line)
    return 0

tally = 0
for line in lines:
    # determine instructions
    # add this number to instruction tally
    tally += instructions_for(line)

print("tally is: ")
print(tally)

