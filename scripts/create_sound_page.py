#!/usr/bin/env python3
"""Create the 'Sound' page of the website, docs/sound.md, on which all music and sound effects
of the game can be played: those of now, and those of the past, from the history of the repository.

The music and sound effects of now are copied to the website by scripts/copy_assets_to_website.py.
Those of the past are played from jsDelivr, which serves the files of a GitHub repository
at any commit, so that these need not be stored twice.

Usage, from the root of the repository, in a clone with its full history:

    python3 scripts/create_sound_page.py
"""

import os
import subprocess

REPOSITORY = "richelbilderbeek/punl"


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout


def blob(commit, path):
    """The hash of the content of a file at a commit, or None if it does not exist there"""
    result = subprocess.run(["git", "rev-parse", "--verify", "--quiet", f"{commit}:{path}"],
                            capture_output=True, text=True)
    return result.stdout.strip() or None


def audio(source):
    return f'<audio controls preload="none" src="{source}"></audio>'


def now_table(folder):
    """The table of the music or sound effects of now"""
    rows = ["| Name | Play |", "|---|---|"]
    for name in sorted(os.listdir(f"assets/{folder}")):
        if name.endswith(".ogg"):
            rows.append(f"| `{name[:-4]}` | {audio(f'{folder}/{name}')} |")
    return "\n".join(rows)


def past_table(folder):
    """The table of the music or sound effects of the past: every earlier version of every file"""
    paths = sorted({line for line in git("log", "--all", "--format=", "--name-only", "--",
                                         f"assets/{folder}/*.ogg").splitlines() if line})
    rows = ["| Name | Until | Commit | Play |", "|---|---|---|---|"]
    for path in paths:
        name = os.path.basename(path)[:-4]
        current = blob("HEAD", path)
        seen = set()
        # From new to old: the commits that changed this file
        for line in git("log", "--format=%H %ad", "--date=short", "--", path).splitlines():
            commit, date = line.split()
            # The version before this commit, if it differs from the version of now
            parents = git("log", "-1", "--format=%P", commit).split()
            if not parents:
                continue
            old = blob(parents[0], path)
            if old is None or old == current or old in seen:
                continue
            seen.add(old)
            url = f"https://cdn.jsdelivr.net/gh/{REPOSITORY}@{parents[0]}/{path}"
            rows.append(f"| `{name}` | {date} | `{parents[0][:7]}` | {audio(url)} |")
    return "\n".join(rows)


def main():
    page = f"""# Sound

All music and sound effects of the game, to play here.
All sound effects and music are placeholders, that will be replaced by human-created sound effects and music
in the future: see [How to help as an audio artist](help_as_audio_artist.md).
All are made by the scripts of the game: [`scripts/create_music.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_music.py)
and [`scripts/create_level_music.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_level_music.py).

The sound of `key`, a key turning in a lock, is a recording and is not made by a script:
it is cut from ['Lock and big key'](https://bigsoundbank.com/lock-and-big-key-s0378.html)
by Joseph Sardin, BigSoundBank.com, in the public domain (CC0).

## Music

{now_table("music")}

## Past music

The music of earlier versions of the game. 'Until' is the date that a song was changed or removed.

{past_table("music")}

## Sound effects

{now_table("sounds")}

## Past sound effects

The sound effects of earlier versions of the game.
'Until' is the date that a sound effect was changed or removed.

{past_table("sounds")}
"""
    with open("docs/sound.md", "w") as file:
        file.write(page)


if __name__ == "__main__":
    main()
