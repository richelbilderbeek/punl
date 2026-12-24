#!/usr/bin/env python3
"""Update the first proof of each requirement that is done, in docs/requirements.md,
to the exact line of the test of that requirement.

A requirement that is done is tested by one test, of which the documentation starts with
`/// Tests Rx.y:`. Its first piece of proof links to that line, such as
`https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/src/game.rs#L123`.
As lines move when the code changes, run this script after changing the code:

    python3 scripts/update_requirement_status_links.py

Use `--self-test` to test this script.
"""

import glob
import re
import sys

CODE = "https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/"
REQUIREMENTS = "docs/requirements.md"


def test_lines(sources):
    """The file and line number of the test of each requirement, from (file, text) pairs"""
    lines = {}
    for name, text in sources:
        for index, line in enumerate(text.split("\n"), start=1):
            match = re.match(r"\s*/// Tests (R[\d.]+):", line)
            if match:
                lines[match.group(1)] = (name, index)
    return lines


def update(requirements, lines):
    """The requirements, with the 'Done' links pointing to the line of their test"""

    def link(match):
        number = match.group(1)
        if number not in lines:
            return match.group(0)
        name, index = lines[number]
        return f"| {number} |{match.group(2)}| Done | [1]({CODE}{name}#L{index}){match.group(3)} |"

    return re.sub(
        r"^\| (R[\d.]+) \|(.*)\| Done \| \[1\]\(" + re.escape(CODE) + r"[^)]*\)((?:, \[\d+\]\([^)]*\))*) \|$",
        link,
        requirements,
        flags=re.M,
    )


def self_test():
    lines = test_lines([("src/a.rs", "fn a() {}\n    /// Tests R1.2: Something\n    #[test]")])
    assert lines == {"R1.2": ("src/a.rs", 2)}
    before = (f"| R1.2 | Something | Done | [1]({CODE}src/b.rs#L9), [2](y.png) |\n"
              "| R1.3 | Other | To do | [1](x) |")
    after = update(before, lines)
    assert after == (f"| R1.2 | Something | Done | [1]({CODE}src/a.rs#L2), [2](y.png) |\n"
                     "| R1.3 | Other | To do | [1](x) |"), after
    print("Self-test passed")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return
    sources = []
    for pattern in ["src/**/*.rs", "examples/*.rs", "tests/*.rs"]:
        for name in sorted(glob.glob(pattern, recursive=True)):
            with open(name) as file:
                sources.append((name, file.read()))
    with open(REQUIREMENTS) as file:
        requirements = file.read()
    updated = update(requirements, test_lines(sources))
    if updated != requirements:
        with open(REQUIREMENTS, "w") as file:
            file.write(updated)


if __name__ == "__main__":
    main()
