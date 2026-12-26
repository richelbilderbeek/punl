# Instructions for AI agents

This is 'Punl: a 2D Journey', a true 2D platform game written in Rust with the Bevy game engine.

To contribute, follow the section 'AI-powered contributions' of the 'Contributing' page:
[on the website](https://richelbilderbeek.github.io/punl/contributing/#ai-powered-contributions)
or [in this repository](docs/contributing.md#ai-powered-contributions).
It has a prompt that sums up how to contribute.

In short:

- The requirements are in [`docs/requirements.md`](docs/requirements.md):
  a change never conflicts with these
- Work test-driven, as described in [`CLAUDE.md`](CLAUDE.md)
- Before committing, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` and `pyspelling -c .spellcheck.yml`; the code coverage stays at 100%
- Changes go via a Pull Request to `main`
- Be friendly: everyone works on this game for fun, in their spare time
