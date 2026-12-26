---
tags:
  - contributing
  - helping
  - reporting
  - submitting
---

# Contributing

Awesome that you are reading this.

This GitHub follows the [Contributor Covenant Code of Conduct](code_of_conduct.md).

- You want to help? Awesome! See [the 'Helping' section](#helping)
- For reporting bugs, see [how to report a bug](report_a_bug.md)
- For questions, you can create an Issue
- Code changes go via Pull Requests
- Contributing with an AI agent? See [the 'AI-powered contributions' section](#ai-powered-contributions)

## Helping

Punl is not perfect.
Here are some ways to improve it:

- Help by playing the game,
  see [How to help as a beta tester](help_as_beta_tester.md)
- Help by writing code,
  see [How to help as a developer](help_as_developer.md)
- Help by improving artwork,
  see [How to help as a graphical artist](help_as_graphical_artist.md)
- Help by improving sound and music,
  see [How to help as an audio artist](help_as_audio_artist.md)

## Playtesting

We are looking for playtesters!
New players help us most: by watching where they get stuck or die,
we can tune the difficulty of the levels.
If you would like to playtest, or know someone who would,
see [How to help as a beta tester](help_as_beta_tester.md)
or say hello at the [Issues](https://github.com/richelbilderbeek/punl/issues).

## Submitting code

Submitted code should follow these quality guidelines:

- The submitted code is considered useful
- The submitted code is tested 100%
- All other tests keep passing

Emails with code will not be accepted.

Whenever a Pull Request is merged, the person that created it is thanked.

## AI-powered contributions

You are welcome to contribute with the help of an AI agent, such as Claude Code.
To make this go smoothly, copy-paste the prompt below to your agent,
and replace the last line with what you want to do.

The rules that the agent follows are those of any contributor:
it works test-driven, keeps all checks passing,
and does not change the requirements without the agreement of the repo owner.
A collaborator's Pull Request that is small and harmless is accepted for the repo owner by his AI agent;
others are decided upon by [`richelbilderbeek`](https://github.com/richelbilderbeek).

```text
You will contribute to the game 'Punl: a 2D Journey',
at https://github.com/richelbilderbeek/punl, written in Rust with the Bevy game engine.

Before you start:
- Fork the repository and clone your fork
- Read CLAUDE.md, docs/requirements.md, docs/contributing.md
  and docs/ai_communication/README.md, and follow these
- The requirements are leading: a change never conflicts with docs/requirements.md.
  If what I ask conflicts with a requirement, tell me in a friendly way,
  with a link to that requirement, and do not make the change

Work test-driven, in this order:
1. Add the requirement to docs/requirements.md, with the status 'To do',
   linking to a GitHub issue that you create for it
2. Add a test that fails, of which the documentation starts with
   `/// Tests R[number]: [the text of the requirement]`
3. Make the test pass, set the status to 'Done'
   and run `python3 scripts/update_requirement_status_links.py`

Before every commit, run these, and fix everything they report:
- `cargo fmt`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`; the code coverage stays at 100%
- `pyspelling -c .spellcheck.yml`; add new correct words to .wordlist.txt

Keep the change small and focused on one thing.
Do not change the CI workflows, .github/, CLAUDE.md, Cargo.toml dependencies
or the rules for collaboration: ask the repo owner instead.
Never add secrets, network access or code that runs external programs.

When done, push to a branch of your fork and open a Pull Request to `main`,
which describes what changed and why, with a screenshot if the game looks different.
Be friendly: everyone works on this game for fun, in their spare time.

What I want to contribute:
[describe your idea here]
```

## Submitting bugs

Awesome. These are your options:

- Add an issue, with the test that fails
- Submit a pull request, with the failing test, to the
  `main` or `develop` branch
- Send [`richelbilderbeek`](https://github.com/richelbilderbeek) an email.
  [`richelbilderbeek`](https://github.com/richelbilderbeek)
  will make an issue of it

If the report was good enough to reproduce the bug
and the bug was not reported yet,
you will be mentioned in [the acknowledgments](acknowledgments.md).

## Branching policy

- The `main` branch should always build successfully
- The `develop` branch is for developers
