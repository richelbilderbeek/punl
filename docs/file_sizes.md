# File sizes

How much storage the project takes.
This page is updated whenever the code changes.

## The current version

<!-- The results start here -->

These are measured when the website is built.

<!-- The results end here -->

The files needed to build the executable are [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml), [`Cargo.lock`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.lock),
the code in [`src`](https://github.com/richelbilderbeek/punl/tree/main/src) and the assets in [`assets`](https://github.com/richelbilderbeek/punl/tree/main/assets).

## History

How much storage the project takes, for the commits that changed it:
by at least 1 percent, compared to the commit before it. The oldest commit is at the left.

[![How much storage the project takes, per commit](file_sizes/file_sizes.svg)](file_sizes/file_sizes.svg)

The commits are in [this table](file_sizes.csv),
which is stored as [`docs/file_sizes.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/file_sizes.csv)
and is updated when the website is built.

The sizes are measured by the script [`scripts/update_file_sizes.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/update_file_sizes.py),
the graph is made by the script [`docs/scripts/create_file_sizes_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_file_sizes_plot.py).
