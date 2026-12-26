# Run-time speed profile

Where the game spends its time while it is played.
A player walks and jumps to the right through a level,
in a game without a window, while a profiler measures what the game is doing.
This page is updated whenever the code changes.

## How long a frame takes

The game needs a frame every 16.7 milliseconds, to show 60 frames per second.
Drawing the frames is not measured here.

<!-- The results start here -->

These are measured when the website is built.

<!-- The results end here -->

## Flame graph

Each bar is a function: the wider the bar, the more time the game spends in it.
A bar above another bar is a function that the function below it calls.
Click a bar to zoom in.

[![Flame graph](profile/flame_graph.svg)](profile/flame_graph.svg)

## History

How long a frame takes, for the commits that changed the runtime speed:
by at least 10 percent, compared to the commit before these. The oldest commit is at the left.

[![How long a frame takes, per commit](profile/runtime_speed_profile.svg)](profile/runtime_speed_profile.svg)

The dashed line is the maximum time a frame can take: 16.7 milliseconds, for 60 frames per second.

The commits are in [this table](runtime_speed_profiles.csv),
which is updated when the website is built.
