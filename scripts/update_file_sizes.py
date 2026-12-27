"""Measure how much storage the project takes, for the 'File sizes' page.

For every commit of the main branch, from the oldest to the newest, this measures:

- the size of the full repository, including its version history:
  the stored size of all files and versions that the commit needs
- the size of the repository without version history, such as a shallow copy:
  the size of the files of that commit
- the size of the files needed to build the executable:
  `Cargo.toml`, `Cargo.lock`, the code in `src` and the assets in `assets`

The commits that changed these sizes are written to the table docs/file_sizes.csv:
a commit is added when one of its sizes differs by at least 1 percent
from those of the newest commit in the table.
The sizes of the current version are written into docs/file_sizes.md.

This needs the full version history: on GitHub Actions, check out with `fetch-depth: 0`.

Usage, from the root of the repository:

    python3 scripts/update_file_sizes.py

Use `--self-test` to test this script without touching any files.
"""

import csv
import io
import subprocess
import sys

TABLE = "docs/file_sizes.csv"
PAGE = "docs/file_sizes.md"
COLUMNS = [
    "Commit",
    "Full repository (MB)",
    "Without version history (MB)",
    "Files to build (MB)",
    "Commit message",
]
MEASURES = COLUMNS[1:4]
# The files needed to build the executable: these files, and all files in these folders
BUILD_FILES = ["Cargo.toml", "Cargo.lock"]
BUILD_FOLDERS = ["src/", "assets/"]
# The results on the page are between these lines
START = "<!-- The results start here -->"
END = "<!-- The results end here -->"
MEGABYTE = 1_000_000


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout


def is_needed_to_build(path):
    """Is a file needed to build the executable?"""
    return path in BUILD_FILES or any(path.startswith(folder) for folder in BUILD_FOLDERS)


def stored_sizes():
    """The size that each object of the repository takes in storage, by its name"""
    sizes = {}
    output = git("cat-file", "--batch-all-objects", "--batch-check=%(objectname) %(objectsize:disk)")
    for line in output.splitlines():
        name, size = line.split()
        sizes[name] = int(size)
    return sizes


def file_sizes(commit):
    """The size of all files of a commit, and of the files needed to build the executable"""
    total = 0
    to_build = 0
    for line in git("ls-tree", "-r", "-l", commit).splitlines():
        details, path = line.split("\t", 1)
        size = details.split()[3]
        if size == "-":
            continue
        total += int(size)
        if is_needed_to_build(path):
            to_build += int(size)
    return total, to_build


def changed_size(previous, current):
    """Does the current commit change the sizes, compared to the previous one?"""
    if previous is None:
        return True
    return any(
        abs(float(current[measure]) - float(previous[measure])) >= 0.01 * max(float(previous[measure]), 1e-9)
        for measure in MEASURES
    )


def add_to_history(history, current):
    """The history, oldest first, with the current commit if it changed the sizes"""
    if changed_size(history[-1] if history else None, current):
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


def results(current):
    """The sizes of the current version, as Markdown"""
    return "\n".join(
        [
            "| What | Size (MB) |",
            "|------|-----------|",
            f"| The full repository, including its version history | {current[MEASURES[0]]} |",
            f"| The repository without version history, such as a shallow copy | {current[MEASURES[1]]} |",
            f"| The files needed to build the executable | {current[MEASURES[2]]} |",
        ]
    )


def with_results(page, current):
    """The page, with the sizes of the current version between the lines that mark them"""
    before, rest = page.split(START, 1)
    _, after = rest.split(END, 1)
    return f"{before}{START}\n\n{results(current)}\n\n{END}{after}"


def measure_history():
    """The history of the sizes of all commits of the main branch, oldest first,
    and the sizes of the newest commit"""
    sizes = stored_sizes()
    commits = git("rev-list", "--first-parent", "--reverse", "HEAD").split()
    history = []
    stored = 0
    previous = None
    current = None
    for commit in commits:
        # The objects this commit needs, that the commit before it did not need
        excluded = [f"^{previous}"] if previous else []
        for line in git("rev-list", "--objects", commit, *excluded).splitlines():
            stored += sizes.get(line.split()[0], 0)
        total, to_build = file_sizes(commit)
        current = {
            "Commit": commit,
            MEASURES[0]: f"{stored / MEGABYTE:.3f}",
            MEASURES[1]: f"{total / MEGABYTE:.3f}",
            MEASURES[2]: f"{to_build / MEGABYTE:.3f}",
            "Commit message": git("log", "-1", "--format=%s", commit).strip(),
        }
        history = add_to_history(history, current)
        previous = commit
    return history, current


def main():
    history, current = measure_history()
    with open(TABLE, "w") as file:
        file.write(to_csv(history))
    with open(PAGE) as file:
        page = file.read()
    with open(PAGE, "w") as file:
        file.write(with_results(page, current))
    print(f"The table has {len(history)} of the commits")


def self_test():
    def row(commit, full, shallow, build, message):
        return dict(zip(COLUMNS, [commit, full, shallow, build, message]))

    old = row("a" * 40, "10.000", "5.000", "2.000", "Old")
    same = row("b" * 40, "10.050", "5.000", "2.000", "About the same size")
    bigger = row("c" * 40, "12.000", "6.000", "2.500", "Bigger, with a comma")
    history = add_to_history([old], same)
    assert history == [old], history
    history = add_to_history(history, bigger)
    assert [entry["Commit"] for entry in history] == ["a" * 40, "c" * 40], history
    text = to_csv(history)
    assert text.splitlines()[0] == ",".join(COLUMNS), text
    assert from_csv(text) == history
    page = with_results(f"# File sizes\n\n{START}\n\nOld results\n\n{END}\n\nMore", bigger)
    assert "| The files needed to build the executable | 2.500 |" in page, page
    assert "Old results" not in page and page.endswith("More"), page
    assert is_needed_to_build("src/game.rs") and is_needed_to_build("Cargo.toml")
    assert not is_needed_to_build("docs/index.md")
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()
