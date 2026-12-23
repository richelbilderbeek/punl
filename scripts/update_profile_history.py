"""Update the per-commit history of how long a frame takes, on the 'Run-time speed profile' page.

Run after `cargo run --release --example profile`, which writes docs/profile/frame_times.json,
and before the website is built:

    python3 scripts/update_profile_history.py

The history of earlier commits is read from the website as it is now,
so that it does not need to be kept in the repository.
A commit is added to the history when it changed the runtime speed:
when one of its frame times differs by at least 10 percent from those of the newest commit in it.
Use `--self-test` to test this script without touching any files.
"""

import json
import os
import subprocess
import sys
import urllib.request

REPO = "https://github.com/richelbilderbeek/super_ardean_brothers"
WEBSITE = "https://richelbilderbeek.github.io/super_ardean_brothers"
PAGE = "docs/run_time_speed_profile.md"
FRAME_TIMES = "docs/profile/frame_times.json"
HISTORY = "docs/profile/history.json"
START = "<!-- The history starts here -->"
END = "<!-- The history ends here -->"
HEADER = (
    "| Commit | Average frame (ms) | Median frame (ms) | Slowest frame (ms) | Commit message |\n"
    "|--------|--------------------|-------------------|--------------------|----------------|\n"
)
MEASURES = ["average", "median", "slowest"]


def changed_speed(previous, current):
    """Does the current commit change the runtime speed, compared to the previous one?"""
    if previous is None:
        return True
    return any(
        abs(current[measure] - previous[measure]) >= 0.1 * max(previous[measure], 1e-9)
        for measure in MEASURES
    )


def add_to_history(history, current):
    """The history, newest first, with the current commit if it changed the runtime speed"""
    history = [entry for entry in history if entry["commit"] != current["commit"]]
    if changed_speed(history[0] if history else None, current):
        history = [current] + history
    return history


def table(history):
    """The history as a Markdown table, in which the commit and its message link to the commit"""
    rows = []
    for entry in history:
        url = f"{REPO}/commit/{entry['commit']}"
        message = entry["message"].replace("|", "/").replace("[", "(").replace("]", ")")
        rows.append(
            f"| [`{entry['commit'][:7]}`]({url}) | {entry['average']:.3f} | {entry['median']:.3f} "
            f"| {entry['slowest']:.3f} | [{message}]({url}) |\n"
        )
    return HEADER + "".join(rows)


def write_table(page, history):
    """The page, with the history between its markers"""
    before = page.split(START)[0]
    after = page.split(END)[1]
    return f"{before}{START}\n\n{table(history)}\n{END}{after}"


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout.strip()


def read_old_history():
    """The history as it is on the website now, or an empty history if it cannot be read"""
    try:
        with urllib.request.urlopen(f"{WEBSITE}/profile/history.json", timeout=30) as response:
            return json.loads(response.read())
    except Exception as error:  # noqa: BLE001: a missing history starts a new one
        print(f"No earlier history: {error}")
        return []


def main():
    with open(FRAME_TIMES) as file:
        current = json.load(file)
    current["commit"] = os.environ.get("GITHUB_SHA") or git("rev-parse", "HEAD")
    current["message"] = git("log", "-1", "--format=%s", current["commit"])
    history = add_to_history(read_old_history(), current)
    with open(HISTORY, "w") as file:
        json.dump(history, file, indent=1)
    with open(PAGE) as file:
        page = file.read()
    with open(PAGE, "w") as file:
        file.write(write_table(page, history))
    print(f"The history has {len(history)} commits")


def self_test():
    old = {"commit": "a" * 40, "message": "Old", "average": 1.0, "median": 1.0, "slowest": 2.0}
    same = {"commit": "b" * 40, "message": "Same speed", "average": 1.05, "median": 1.0, "slowest": 2.0}
    slower = {"commit": "c" * 40, "message": "Slower | [x]", "average": 2.0, "median": 1.5, "slowest": 3.0}
    history = add_to_history([old], same)
    assert history == [old], history
    history = add_to_history(history, slower)
    assert [entry["commit"] for entry in history] == ["c" * 40, "a" * 40], history
    page = write_table(f"# Page\n\n{START}\n{END}\n", history)
    assert HEADER in page
    url = f"{REPO}/commit/{'c' * 40}"
    assert f"| [`ccccccc`]({url}) | 2.000 | 1.500 | 3.000 | [Slower / (x)]({url}) |" in page, page
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()
