# fs-tally: Design

`fs-tally` is the counting library of FreeSynergy: pure strategies over ballots. It is used by `fs-forms` (surveys, polls) and `fs-decisions` (decisions), and can be used by anyone: by default it depends only on `thiserror` and the leaf crate `fs-kernel-registry`; the feature `condition` adds the interface contract, the feature `lots` adds `sha2`.

## Place in the family (whose data?)

A library has no data of its own. `fs-tally` never sees a person: a ballot is the voice of "one", and who that was is not its business. The urn that collects ballots without a link to a person is `fs-ballot`; the program that owns the decision (`fs-decisions`, `fs-forms`) owns the question, the electorate, the smallest group and the deadline. The creator fixes the method BEFORE the vote (decision b7, 17.11.).

## Ballots and methods

| Ballot form | Used by |
|---|---|
| `Single(choice)` | plurality, majority, supermajority |
| `Multiple(choices)` | approval |
| `Ranking(choices best to worst)` | Schulze, instant runoff, Borda |
| `Scores(choice, i32)` | score, consent (1 = objection, 0 = none), systemic consensing (resistance 0 to 10), availability (date poll, 0 to 2) |

Patterns: Strategy in a Registry (`DecisionMethod`, one struct per method, found by its word in `methods()`), Value objects (`Arguments`, `Tally`, `OptionResult`), Tagged union (`Ballot`: four gestures, a closed set in practice). Parameters of a method are arguments that the method itself checks.

Rules that do not bend:

- A ballot without content is dropped before counting; a ballot the method's `check` refuses is an error that says why.
- No method uses chance. Equal results share a rank; several winners are listed together, and `Tally::tie` says which of them are at the cut line with more of them than places left, and how many are left (argument `places` of the methods that count totals, default 1; consent has its own rule). Winners above the cut have passed. A lot order is a step of its own that the caller asks for, over the tied choices only.
- Held-back answers (`evaluate_with_held_back`): if the answers that are not shown could change a decided result, nobody is named.
- Schulze uses winning votes as the strength of a pairwise defeat; unranked choices are below every ranked one and equal to each other.
- Systemic consensing is provisional: a choice missing from a ballot counts as resistance 10.

## Conditions (feature `condition`)

Pattern: Specification (leaves of the contract's Composite), Factory Method in a Registry. `tally.passed` and `tally.consensus` read only the `about.tally.` facts of `condition::facts`, never the bus. Unreadable facts or a count that is not closed = `Open`; closed without a winner = `No` (`Open` while answers are held back). With a tie the same holds for a tied choice, for the question without `choice` and for consensus; `tally.passed` with a winner above the cut is `Yes`. The facts name the tied choices (`about.tally.at-cut.<id>`), their number (`about.tally.tied`) and the places left (`about.tally.places-left`); facts that do not add up are unreadable. "For" is counted only where the gesture says it (single choice, approval), over the counted ballots; held-back answers keep unanimity `Open`.

## Lot orders (feature `lots`)

Pattern: Strategy in a Registry (`LotOrder`: `Lot`, `Chance`). Pure functions of (seed, candidates), rule `lot.sha256.v1`; the encodings stand in the module docs of `lots`, the test vectors are made with `sha256sum`. Where the seed comes from (commit and reveal, a beacon) is the matter of the module that owns the decision.

## Tests

Oracles: the Schulze example of 45 voters (E wins; order E, A, C, B, D) from Schulze's text, an independent brute-force reference (every simple path, max of the weakest edge) against the library on pseudo-random partial rankings, the Condorcet property (a choice that beats all others pairwise is the only winner). Mutants of the core rules are run by hand before a tag (see CHANGELOG).

## Not here

Storage, anonymity, tokens, minimum group (`fs-ballot`); weights of voters; proportional and other multi-winner methods (`places` only takes the best so many); any clock.
