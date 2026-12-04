import json
import sys
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

START = "<!-- leaderboard:start -->"
END = "<!-- leaderboard:end -->"


def display_name(member):
    name = member["name"] or f'Anonymous #{member["id"]}'
    # Encode punctuation so player names cannot introduce Markdown or HTML.
    return "".join(c if c.isalnum() or c == " " else f"&#{ord(c)};" for c in name)


def update(board):
    players = sorted(board["members"].values(), key=lambda m: (-m["local_score"], m["id"]))
    rows = ["| Rank | Member | Stars | Local score |", "| ---: | --- | ---: | ---: |"]
    previous_score = None
    for position, player in enumerate(players, 1):
        score = player["local_score"]
        if score != previous_score:
            rank = position
        rows.append(f'| {rank} | {display_name(player)} | {player["stars"]} | {score} |')
        previous_score = score

    updated = datetime.now(ZoneInfo("America/Toronto")).strftime("%b %d, %Y at %H:%M %Z")
    rows.extend(["", f"<sub><em>Last updated {updated}. Scheduled to refresh every 30 minutes during December.</em></sub>"])

    readme = Path("README.md")
    before, section = readme.read_text().split(START)
    _, after = section.split(END)
    readme.write_text(before + START + "\n\n" + "\n".join(rows) + "\n\n" + END + after)


if __name__ == "__main__":
    update(json.load(sys.stdin))
