"""Create the graph of the commits that changed how much storage the project takes,
docs/file_sizes/file_sizes.svg, from docs/file_sizes.csv, for the 'File sizes' page.

Usage, from the root of the repository, after scripts/update_file_sizes.py:

    python3 docs/scripts/create_file_sizes_plot.py

Each commit is a timepoint, of which the commit is not shown.
The y-axis shows the size in megabytes.
The size of the full repository, of the repository without version history,
and of the files needed to build the executable are each a line in their own color.
This needs only Python: the graph is written as SVG.
Use `--self-test` to test this script without touching any files.
"""

import csv
import os
import sys

TABLE = "docs/file_sizes.csv"
PLOT = "docs/file_sizes/file_sizes.svg"
# Each size, in its own color
LINES = [
    ("Full repository (MB)", "Full repository", "#4080ff"),
    ("Without version history (MB)", "No history", "#40c040"),
    ("Files to build (MB)", "To build", "#ff4040"),
]
WIDTH, HEIGHT = 640, 360
LEFT, RIGHT, TOP, BOTTOM = 70, 130, 20, 50


def plot(rows):
    """The SVG document of the graph of the rows of the table, oldest first"""
    values = [float(row[column]) for row in rows for column, _, _ in LINES]
    highest = max(values + [1.0])
    count = max(len(rows), 1)

    def x(index):
        return LEFT + (WIDTH - LEFT - RIGHT) * (index / (count - 1) if count > 1 else 0.5)

    def y(value):
        return TOP + (HEIGHT - TOP - BOTTOM) * (1 - value / highest)

    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" '
        f'viewBox="0 0 {WIDTH} {HEIGHT}" font-family="sans-serif" font-size="12">',
        f'<rect width="{WIDTH}" height="{HEIGHT}" fill="white"/>',
        f'<line x1="{LEFT}" y1="{TOP}" x2="{LEFT}" y2="{HEIGHT - BOTTOM}" stroke="black"/>',
        f'<line x1="{LEFT}" y1="{HEIGHT - BOTTOM}" x2="{WIDTH - RIGHT}" y2="{HEIGHT - BOTTOM}" stroke="black"/>',
    ]
    # The y-axis, in megabytes
    for step in range(5):
        value = highest * step / 4
        parts.append(f'<text x="{LEFT - 8}" y="{y(value) + 4:.1f}" text-anchor="end">{value:.1f}</text>')
        parts.append(
            f'<line x1="{LEFT - 4}" y1="{y(value):.1f}" x2="{LEFT}" y2="{y(value):.1f}" stroke="black"/>'
        )
    parts.append(
        f'<text x="16" y="{(TOP + HEIGHT - BOTTOM) / 2}" text-anchor="middle" '
        f'transform="rotate(-90 16 {(TOP + HEIGHT - BOTTOM) / 2})">Size (MB)</text>'
    )
    parts.append(
        f'<text x="{(LEFT + WIDTH - RIGHT) / 2}" y="{HEIGHT - 15}" text-anchor="middle">'
        "Commits that changed the sizes, oldest at the left</text>"
    )
    # A line for each size, with a dot at each commit
    for index, (column, name, color) in enumerate(LINES):
        points = " ".join(f"{x(i):.1f},{y(float(row[column])):.1f}" for i, row in enumerate(rows))
        parts.append(f'<polyline fill="none" stroke="{color}" stroke-width="2" points="{points}"/>')
        for i, row in enumerate(rows):
            parts.append(f'<circle cx="{x(i):.1f}" cy="{y(float(row[column])):.1f}" r="2" fill="{color}"/>')
        legend_y = TOP + 10 + 20 * index
        parts.append(
            f'<line x1="{WIDTH - RIGHT + 15}" y1="{legend_y}" x2="{WIDTH - RIGHT + 35}" y2="{legend_y}" '
            f'stroke="{color}" stroke-width="2"/>'
        )
        parts.append(f'<text x="{WIDTH - RIGHT + 40}" y="{legend_y + 4}">{name}</text>')
    parts.append("</svg>")
    return "\n".join(parts)


def main():
    with open(TABLE) as file:
        rows = list(csv.DictReader(file))
    os.makedirs(os.path.dirname(PLOT), exist_ok=True)
    with open(PLOT, "w") as file:
        file.write(plot(rows))


def self_test():
    rows = [
        {"Commit": "a" * 40, "Full repository (MB)": "1.0", "Without version history (MB)": "0.9",
         "Files to build (MB)": "0.4", "Commit message": "Old"},
        {"Commit": "c" * 40, "Full repository (MB)": "2.0", "Without version history (MB)": "1.5",
         "Files to build (MB)": "0.6", "Commit message": "Bigger"},
    ]
    svg = plot(rows)
    assert svg.count("<polyline") == 3, svg
    colors = {color for _, _, color in LINES}
    assert len(colors) == 3
    assert all(f'stroke="{color}"' in svg for color in colors)
    # The commits are not visible
    assert "aaaaaaa" not in svg and "ccccccc" not in svg and "Bigger" not in svg
    assert "Size (MB)" in svg
    assert plot([]).count("<polyline") == 3
    print("Self-test passed")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
    else:
        main()
