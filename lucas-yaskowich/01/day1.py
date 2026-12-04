import argparse

parser = argparse.ArgumentParser(description="Process text")
parser.add_argument("filename")

args = parser.parse_args()

with open(args.filename, "r", encoding="utf-8") as file:
    lines = file.read().splitlines()

seen = dict()

for line in lines:
    line.strip()

    # add lines to a dictionary of form line: times seen
    # if line is a key in seen, add 1 to its value
    if line in seen:
        seen[line] += 1
    # else add line as a key w/ val 1 
    else:
        seen[line] = 1


s = {k: v for k, v in sorted(seen.items(), key=lambda item: item[1])}

three = list(s)[:3]
count = 1

for i in three:
    count = count * int(i)

print(f"count is {count}")
