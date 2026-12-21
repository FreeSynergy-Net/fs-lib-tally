# Checklist: fs-lib-tally

What is left to complete THIS repo (crate `fs-tally`, version 0.4.0). Tick the existing line in the same commit that does the work.

- [ ] Registry pin for fs-module-survey: that module still takes `fs-tally` 0.3.0 from a git commit and gets no tag before it uses a registry version (the pin card in fs-module-survey). Needs a registry-published `fs-tally` (0.4.0 is tagged) and the pin change in fs-module-survey (card there).
- [ ] CI line: run the check on pull requests (branch `unreviewed/pr-trigger`).
- [ ] Nothing else is open in the README or CHANGELOG (read 14.12.2026); new items go here as `[ ]` lines.
- [ ] Release notes for the next tag (b9): version 0.5.0 in the manifest AND in `semver.yml`, plus a "Changed:" line in the changelog (the 0.7.0 line of interfaces and registry is a breaking move: `fs-tally` re-exports `fs_kernel_registry` types).
- [ ] 21.12. ABIF and PrefLib export, licences first · Export formats after licence check.
- [ ] 21.12. Cards DS12-6 to DS12-12 (tally leaves review) and systemic places-2 without lower bound (DS12-11) · open
- [ ] 21.12. Compare fs-lib-tally with crates tallystick, stv-rs and wybr · Check existing crates first.
- [ ] 21.12. Counting by participant kind across existing data · Counting covers known people, AI, anonymous, restricted, groups and roles, evaluated multi-dimensionally over existing data
- [ ] 21.12. Decision method factory and ballot forms grow · a new procedure edits the enum and the factory; the forms repo has a second method enum
- [ ] 21.12. DS-1b: tally check and availability as procedure · Before DS-7.
- [ ] 21.12. DS1-1: Arguments take whole numbers only · Widen with the first text argument.
- [ ] 21.12. DS1b-1: "the earliest" is the first listed choice · Document that the caller passes the time windows in time order.
- [ ] 21.12. Name clash for completion percentages · The name Tally is taken by the vote counting library; pick another name for the two percents, for example Completion
- [ ] 21.12. New procedures as objects (Karrot, sociocracy) · Each new procedure is one object plus one registry entry; Karrot weights voters and needs its own card
- [ ] 21.12. Release notes for version 0.5.0 · Version 0.5.0 in the manifest and in the semver file, plus a "Changed" line in the changelog, because the interfaces and registry 0.7.0 move re-exports registry types
- [ ] 21.12. Rename fs-tally to fs-lib-tally · Library rename with its crates
- [ ] 21.12. Selectable decision procedures · Consensus, majority, consent, ranked choice, single decision and the other procedures from ADR 0087 are offered for joining and for extending a question; a threshold is just one procedure among them, and the rule bot carries out each result
- [ ] 21.12. Survey check function instead of accepts · replace the accepts function by a check that says why a ballot is refused, the date poll as a procedure; version 0.3.0 breaking
- [ ] 21.12. Tally leaves as decision rules (DC-8) · Passed and consensus leaves become rules with winners, rejected and pending answers; the condition keys stay the same
- [ ] 21.12. Tally procedure threshold (percent or count) before DS-7 · Needed before DS-7.
- [ ] 21.12. Tally rules: Threshold, Weighted, BallotRule, BudgetFill · Appends four vote-counting rules without breaking 0.1.0; first budget rule counts by votes what fits the budget, marked as open labelled; Equal Shares may be chosen later (decided 02.12.)
- [ ] 21.12. Tally library without a user interface · Listed as "tally without interface" in the program list
