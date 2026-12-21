# Checklist: fs-lib-tally

What is left to complete THIS repo (crate `fs-tally`, version 0.4.0). Tick the existing line in the same commit that does the work.

- [ ] Registry pin for fs-module-survey: that module still takes `fs-tally` 0.3.0 from a git commit and gets no tag before it uses a registry version (the pin card in fs-module-survey). Needs a registry-published `fs-tally` (0.4.0 is tagged) and the pin change in fs-module-survey (card there).
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [ ] Nothing else is open in the README or CHANGELOG (read 14.12.2026); new items go here as `[ ]` lines.
- [ ] Release notes for the next tag (b9): version 0.5.0 in the manifest AND in `semver.yml`, plus a "Changed:" line in the changelog (the 0.7.0 line of interfaces and registry is a breaking move: `fs-tally` re-exports `fs_kernel_registry` types).
- [ ] 21.12. Karrot voter weights · Karrot needs a weight per ballot handed in by the decision kind as an argument of evaluation; an earlier decision forbids weights while Karrot is allowed as a group's own visible choice
- [ ] 21.12. Semver check red from base state · fs-tally 0.4.0 compared with registry 0.1.0 keeps semver red; the cause is not fixed
- [ ] 21.12. Semver light gate and version jumps · the light gate skips semver and flags 0.1 to 0.4 as major
