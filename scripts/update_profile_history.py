"""Update the table of the commits that changed the runtime speed, docs/runtime_speed_profiles.csv,
for the 'Run-time speed profile' page.

Run after `cargo run --release --example profile`, which writes docs/profile/frame_times.json,
and before the website is built:

    python3 scripts/update_profile_history.py

The table as it is on the website now is the history of the earlier commits,
so that a CI script, which cannot push, can still extend it.
A commit is added to the table when it changed the runtime speed:
when one of its frame times differs by at least 10 percent from those of the newest commit in it.
Use `--self-test` to test this script without touching any files.
"""

import csv
import io
import json
import os
import subprocess
import sys
import urllib.request

WEBSITE = "https://richelbilderbeek.github.io/super_ardean_brothers"
FRAME_TIMES = "docs/profile/frame_times.json"
TABLE = "docs/runtime_speed_profiles.csv"
COLUMNS = ["Commit", "Average frame (ms)", "Median frame (ms)", "Slowest frame (ms)", "Commit message"]
MEASURES = COLUMNS[1:4]


def changed_speed(previous, current):
    """Does the current commit change the runtime speed, compared to the previous one?"""
    if previous is None:
        return True
    return any(
        abs(float(current[measure]) - float(previous[measure])) >= 0.1 * max(float(previous[measure]), 1e-9)
        for measure in MEASURES
    )


def add_to_history(history, current):
    """The history, oldest first, with the current commit if it changed the runtime speed"""
    history = [row for row in history if row["Commit"] != current["Commit"]]
    if changed_speed(history[-1] if history else None, current):
        history = history + [current]
    return history


def to_csv(history):
    """The history as a CSV table"""
    text = io.StringIO()
    writer = csv.DictWriter(text, fieldnames=COLUMNS, lineterminator="\n")
    writer.writeheader()
    writer.writerows(history)
    return text.getvalue()


def from_csv(text):
    """The history from a CSV table"""
    return list(csv.DictReader(io.StringIO(text)))


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout.strip()


def read_old_history():
    """The table as it is on the website now, or an empty table if it cannot be read"""
    try:
        with urllib.request.urlopen(f"{WEBSITE}/runtime_speed_profiles.csv", timeout=30) as response:
            return from_csv(response.read().decode())
    except Exception as error:  # noqa: BLE001: a missing table starts a new one
        print(f"No earlier table: {error}")
        return []


def main():
    with open(FRAME_TIMES) as file:
        times = json.load(file)
    commit = os.environ.get("GITHUB_SHA") or git("rev-parse", "HEAD")
    current = {
        "Commit": commit,
        "Average frame (ms)": f"{times['average']:.3f}",
        "Median frame (ms)": f"{times['median']:.3f}",
        "Slowest frame (ms)": f"{times['slowest']:.3f}",
        "Commit message": git("log", "-1", "--format=%s", commit),
    }
    history = add_to_history(read_old_history(), current)
    with open(TABLE, "w") as file:
        file.write(to_csv(history))
    print(f"The table has {len(history)} commits")


def self_test():
    def row(commit, average, median, slowest, message):
        return dict(zip(COLUMNS, [commit, average, median, slowest, message]))

    old = row("a" * 40, "1.000", "1.000", "2.000", "Old")
    same = row("b" * 40, "1.050", "1.000", "2.000", "Same speed")
    slower = row("c" * 40, "2.000", "1.500", "3.000", "Slower, with a comma")
    history = add_to_history([old], same)
    assert history == [old], history
    history = add_to_history(history, slower)
    assert [entry["Commit"] for entry in history] == ["a" * 40, "c" * 40], history
    text = to_csv(history)
    assert text.splitlines()[0] == ",".join(COLUMNS), text
    assert from_csv(text) == history
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()
