# Development

## Build and run

On Linux, first install the libraries [Bevy](https://bevy.org/) needs:

```bash
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

Then, from the root of the repository:

```bash
cargo run --release
```

## Tests

The game is developed with test-driven development:
first a minimal test, then the code that makes it pass.

Each requirement that is done is tested by exactly one test,
whose documentation starts with `/// Tests Rx.y:` and the text of that requirement.
Other tests that help to test a requirement start with `/// Helps to test Rx.y:`.
The first proof of a requirement that is done links to the exact line of its test.
As lines move when the code changes, update these links by running
[`scripts/update_requirement_status_links.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/update_requirement_status_links.py).

Run the tests with:

```bash
cargo test
```

All game code is in the library ([`src/lib.rs`](https://github.com/richelbilderbeek/punl/blob/main/src/lib.rs) and its modules),
where Bevy systems are tested with an `App` without a window.
[`src/main.rs`](https://github.com/richelbilderbeek/punl/blob/main/src/main.rs) only starts the game in a window.

## Continuous integration

Every push is checked by GitHub Actions:

| Workflow            | What it checks                              |
|---------------------|---------------------------------------------|
| Build               | The game builds without warnings and all tests pass |
| Check code coverage | The tests cover 100% of the code            |
| Check style         | The code follows Clippy, in the pedantic setting |
| Check spelling      | The Markdown files are spelled correctly    |
| Check links         | The Markdown files have no broken links     |
| Deploy website      | Builds this website and puts it online      |
| Release             | Builds the game when a version tag is pushed |

Code coverage is measured with
[cargo-tarpaulin](https://github.com/xd009642/tarpaulin):

```bash
cargo tarpaulin --engine llvm --exclude-files src/main.rs 'examples/*' --fail-under 100 --timeout 1200
```

Correctly spelled words that the spellchecker does not know
go in [`.wordlist.txt`](https://github.com/richelbilderbeek/punl/blob/main/.wordlist.txt).

## Placeholder images

The placeholder images are SVG files with outlines only.
They are created by a Python script:

```bash
python3 scripts/create_placeholder_images.py
```

The order of the tiles in [`assets/levels/tileset.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tileset.svg)
must match the order of `Tile::ALL` in [`src/level.rs`](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs).

## Releases

A release is made by pushing a version tag, for example:

```bash
git tag v0.1
git push origin v0.1
```

The `Release` CI script then builds the game for Linux, Windows and macOS
and attaches these to a GitHub release with the same name as the tag.

## Screenshots

The [screenshots](screenshots.md) are taken with:

```bash
./scripts/take_screenshots.sh 2026-12-20_my_change
```

This puts the screenshots in a new folder, `docs/screenshots/2026-12-20_my_change`.

This uses the example [`examples/screenshot.rs`](https://github.com/richelbilderbeek/punl/blob/main/examples/screenshot.rs).
Without a display, it needs a virtual display and software rendering,
which on Ubuntu are installed with:

```bash
sudo apt install xvfb mesa-vulkan-drivers
```

When adding new screenshots, describe the changes that caused them
in [`docs/screenshots.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/screenshots.md), at the top of the page.

## Music

The music and the sound effects are created by a Python script,
which needs numpy and ffmpeg:

```bash
python3 scripts/create_music.py
```

The song of every level is created by another script,
that picks the mood from the kind of level, and the key, chords and melody from the level number:

```bash
python3 scripts/create_level_music.py
```

## The font image

The image of the open Ardean font on the FAQ page is created by a Python script, which needs Pillow:

```bash
python3 scripts/create_font_image.py
```

## Protecting the repo

To protect the repo against collaborators with bad intent, or a hijacked account
(requirement R26.17), the repo owner uses these settings,
with the [GitHub CLI](https://cli.github.com/),
or at the settings of the repo, at `https://github.com/richelbilderbeek/punl/settings`.

The history of `main` cannot be rewritten, and `main` cannot be deleted:

```bash
gh api -X POST repos/richelbilderbeek/punl/rulesets --input - <<'END'
{"name": "Protect the history of main", "target": "branch", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}},
 "rules": [{"type": "non_fast_forward"}, {"type": "deletion"}]}
END
```

Other changes to `main` go via a Pull Request with passing checks
and the approval of the repo owner, and changes to the files in [`.github/CODEOWNERS`](https://github.com/richelbilderbeek/punl/blob/main/.github/CODEOWNERS)
need the approval of the repo owner. The repo owner (an admin) is exempt:

```bash
gh api -X POST repos/richelbilderbeek/punl/rulesets --input - <<'END'
{"name": "Changes to main go via a Pull Request", "target": "branch", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["~DEFAULT_BRANCH"], "exclude": []}},
 "bypass_actors": [{"actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always"}],
 "rules": [
  {"type": "pull_request", "parameters": {"required_approving_review_count": 1,
   "require_code_owner_review": true, "dismiss_stale_reviews_on_push": true,
   "require_last_push_approval": false, "required_review_thread_resolution": false}},
  {"type": "required_status_checks", "parameters": {"strict_required_status_checks_policy": false,
   "required_status_checks": [{"context": "build"}, {"context": "check_code_coverage"},
    {"context": "check_spelling"}, {"context": "check_style"}]}}]}
END
```

Only the repo owner can create, change or delete release tags,
so that nobody else can publish a release:

```bash
gh api -X POST repos/richelbilderbeek/punl/rulesets --input - <<'END'
{"name": "Only the repo owner makes releases", "target": "tag", "enforcement": "active",
 "conditions": {"ref_name": {"include": ["refs/tags/v*"], "exclude": []}},
 "bypass_actors": [{"actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always"}],
 "rules": [{"type": "creation"}, {"type": "update"}, {"type": "deletion"}]}
END
```

The workflows only get the permissions they ask for, and cannot approve Pull Requests:

```bash
gh api -X PUT repos/richelbilderbeek/punl/actions/permissions/workflow \
  -f default_workflow_permissions=read -F can_approve_pull_request_reviews=false
```

Collaborators have the 'Write' role, not 'Maintain' or 'Admin':

```bash
gh api repos/richelbilderbeek/punl/collaborators --jq '.[] | "\(.login): \(.role_name)"'
gh api -X PUT repos/richelbilderbeek/punl/collaborators/JohannaSoderstrom -f permission=push
```

The branch of a merged Pull Request is deleted:

```bash
gh api -X PATCH repos/richelbilderbeek/punl -F delete_branch_on_merge=true
```

The API key of the `@claude` workflow has a spending limit,
set at [the limits of the Anthropic console](https://console.anthropic.com/settings/limits).

## Website

This website is made with [Zensical](https://zensical.org/).
To view it locally:

```bash
pip install zensical
python3 scripts/copy_assets_to_website.py
zensical serve
```

The script copies the sprites to `docs/sprites` and the animations to `docs/animations`,
for the [Graphics](graphics.md) page,
and the open Ardean font to `docs/fonts`.
This is also done by the CI scripts, so that no file is stored twice.

The animations are made from the sprites by the script
[`scripts/create_animations.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_animations.py).
Run it again after changing a sprite with a moving outline.

The colour-blind versions of the sprites are made by the script
[`scripts/create_colour_blind_sprites.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_colour_blind_sprites.py).
Run it again after changing a sprite.
