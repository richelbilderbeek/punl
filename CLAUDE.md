# Rules for AI agents

- Follow the rules of AI collaboration in
  [`docs/ai_communication/README.md`](docs/ai_communication/README.md)
- All requirements are in [`docs/requirements.md`](docs/requirements.md).
  A change never conflicts with these requirements.
  In case of conflict, notify the repo owner, `richelbilderbeek`, who decides
- Work test-driven:
  (1) add the requirement, with the status 'To do', linking to a GitHub issue,
  (2) add a failing test, of which the documentation starts with `/// Tests R[number]: [text]`,
  (3) make the test pass, set the status to 'Done',
  and run `python3 scripts/update_requirement_status_links.py`
- Before committing, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`
  and `cargo test`. The code coverage stays at 100%
- Be friendly. Collaborators work for fun and in their spare time
- Whenever a Pull Request is merged, the person that created it is thanked:
  write a comment at the Pull Request that thanks its creator by GitHub username
