# FreeSynergy Tally: count votes by well-known methods

**A building block. Ballots go in, a result comes out, and the code never keeps anything.**

`fs-tally` is a small Rust library with eleven counting methods for votes and decisions. You give it the choices and the ballots; it gives back who won, the number for every choice, the rank, and a plain-English note when nothing is decided or a tie needs reading. It has no storage, no clock and no network, so it can sit under a poll, a club ballot, a consent round or a date finder.

## What it can do today

Latest tag: `v0.1.0`. The version in this tree is `0.4.0`; once it is in the registry `freesynergy`, use `fs-tally` with `version = "0.4"` and `registry = "freesynergy"`.

Four ballot forms: one choice, several approved choices, a ranking, a score per choice. Eleven methods:

| Method | Ballot form | What wins | Source |
|---|---|---|---|
| Plurality | one choice | most votes | standard (first past the post) |
| Majority | one choice | more than half of the ballots | standard |
| Supermajority | one choice | at least a set share (51 to 100 percent) | standard |
| Approval | several choices | most approvals | Brams and Fishburn, *Approval Voting* (1983) |
| Score | scores | highest sum | standard (range voting) |
| Schulze | ranking | undefeated by the strongest paths (beatpath, winning votes) | Markus Schulze, "A new monotonic, clone-independent, reversal symmetric, and Condorcet-consistent single-winner election method", *Social Choice and Welfare* 36 (2011) |
| Instant runoff | ranking | last place drops out, its ballots move on, until one has a majority | standard (alternative vote, single-winner STV) |
| Borda | ranking | most points by position | Jean-Charles de Borda (1770) |
| Consent | scores 1 (objection) or 0 | passes when nobody has a serious objection | sociocracy (Sociocracy 3.0 consent decision-making, CC BY-SA, described only) |
| Systemic consensing | resistance 0 to 10 | least total resistance | Paulus and Schrotta, systemic consensing (SK-Prinzip), described only |
| Availability (date poll) | per time window 0 (No), 1 (If needed), 2 (Yes) | suggests the window with the most commitments | own rule |

Things to know:

- A ballot with no content is not counted, whatever the method. A ballot the method cannot take (wrong form, unknown choice, a choice twice, a score outside its range) is an error that says why, never a guess; `check` answers the same for a single ballot.
- No method breaks a tie by chance: all tied winners are listed (and the result says that they are tied), or nothing is decided and the note says why.
- With the feature `lots`, you can ask for a lot order that every participant can check: lots (without putting back) or chance (with putting back) from a seed you bring, by SHA-256 (rule `lot.sha256.v1`). For a tie it takes only the choices at the cut line, for the places left; winners above it have passed.
- `evaluate_with_held_back` takes the number of answers that exist but are not shown yet. If they could change a decided result, it says "not decided yet" instead of naming a winner.
- With the feature `condition`, a result can be asked as a condition: `tally.passed` and `tally.consensus` (every counted ballot is for it). While the count is open the answer is "not decided yet"; closed without a winner it is "no". With a tie, a winner above the cut line has passed, a tied choice has not, and the question without a choice (and consensus) is "no".
- Date rule (`availability`): for a date poll with the answers Yes, If needed, No. `count_answers` counts the three apart, `best_window` suggests the window with the most commitments (Yes plus If needed, no weighting), then fewer "If needed", then the earliest; it suggests nothing when nobody committed. A person decides; this only suggests. As a method of the registry it is `availability` (0 = No, 1 = If needed, 2 = Yes).
- Tests: the Schulze example of the 45 voters from the literature, an independent brute-force reference implementation of Schulze checked against the library on many pseudo-random ballot sets, the Condorcet property, and regression tests from review.

## What it does not do

- It does not store anything, and it does not know who voted. Anonymity and one-vote-per-person are the job of the urn library `fs-ballot`.
- Who may vote, the smallest group size and the deadline are not here. The program that uses this library decides that before the vote.
- No rules for seats and no proportional methods. The argument `places` (plurality, approval, score, Borda, systemic consensing; default 1) only takes the best so many; more choices at the cut line than places is a tie.

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone, forever, and that keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation); the reading version is at <https://freesynergy.github.io/fs-documentation/>.

## For developers

- Workspace crate: `fs-tally`. Entry points: `methods()` (the registry, word -> method), `evaluate(method, &Arguments, choices, ballots)` and `evaluate_with_held_back`. Each method is one strategy behind the trait `DecisionMethod` (Strategy in a Registry); a new method is one object and one `register` call.
- Gates: `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings -W clippy::pedantic`, `cargo test --workspace --all-features --locked`. Minimum Rust 1.89.
- Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code; the work is checked by tests and by an independent review.
- Origin: moved from the crate `fs-forms-methods` of [fs-forms](https://github.com/FreeSynergy-Net/fs-kernel-forms) (own code, moved with its tests).

---

# FreeSynergy Tally: Stimmen nach bekannten Verfahren zählen

**Ein Baustein. Stimmzettel gehen hinein, ein Ergebnis kommt heraus, und der Code speichert nichts.**

`fs-tally` ist eine kleine Rust-Bibliothek mit elf Zählverfahren für Abstimmungen und Beschlüsse. Man gibt die Auswahl und die Stimmzettel hinein und bekommt zurück, wer gewonnen hat, die Zahl je Auswahl, den Rang und einen Satz in einfachem Englisch (Hinweis), wenn nichts entschieden ist oder ein Gleichstand gelesen werden muss. Es gibt keinen Speicher, keine Uhr und kein Netz; darum passt es unter eine Umfrage, einen Vereinsbeschluss, eine Konsent-Runde oder eine Terminfindung.

## Was heute geht

Letzter Tag: `v0.1.0`. Die Version in diesem Baum ist `0.4.0`.

Vier Stimmzettel-Formen: eine Wahl, mehrere gebilligte Wahlen, eine Rangfolge, eine Punktzahl je Auswahl. Elf Verfahren: Plurality (meiste Stimmen), Majority (mehr als die Hälfte), Supermajority (feste Mindest-Quote), Approval (meiste Zustimmungen), Score (höchste Punktsumme), Schulze (Beatpath), Instant Runoff (Letzter scheidet aus), Borda (Punkte nach Rang), Consent (kein schwerwiegender Einwand; Soziokratie) Systemisches Konsensieren (geringster Widerstand, 0 bis 10) und Availability (Terminumfrage, je Fenster 0 bis 2). Quellen stehen in der englischen Tabelle oben.

- Ein leerer Stimmzettel zählt nicht, bei keinem Verfahren. Ein Stimmzettel, den das Verfahren nicht nehmen kann, ist ein Fehler, der sagt warum, nie eine Vermutung.
- Kein Verfahren entscheidet einen Gleichstand durch Zufall: alle gleichen Sieger stehen in der Liste (und das Ergebnis sagt, dass sie gleichauf sind), oder es ist nichts entschieden und der Hinweis sagt warum.
- Mit dem Feature `lots` gibt es auf Wunsch eine Auslosung, die alle nachprüfen können: Lose (ohne Zurücklegen) oder Zufall (mit Zurücklegen) aus einem mitgebrachten Startwert, mit SHA-256 (Regel `lot.sha256.v1`). Bei Gleichstand nehmen nur die an der Schnittlinie teil, für die dort freien Plätze; wer darüber liegt, hat bestanden.
- `evaluate_with_held_back` bekommt die Zahl der Antworten, die es gibt, aber noch nicht gezeigt werden. Könnten sie ein entschiedenes Ergebnis ändern, sagt es „noch nicht entschieden“ statt einen Sieger zu nennen.
- Terminregel (`availability`): für eine Terminumfrage mit den Antworten Ja, Wenn nötig, Nein. `count_answers` zählt die drei getrennt, `best_window` schlägt das Fenster mit den meisten Zusagen vor (Ja plus Wenn nötig, ohne Gewichtung), dann mit weniger „Wenn nötig“, dann das früheste; hat niemand zugesagt, schlägt es nichts vor. Ein Mensch entscheidet; es schlägt nur vor. Als Verfahren der Registry heißt es `availability`.
- Tests: das Schulze-Beispiel mit 45 Wählenden aus der Literatur, eine unabhängige Referenz-Umsetzung von Schulze (Pfade ausprobiert) gegen die Bibliothek auf vielen Zufalls-Stimmzettel-Mengen, die Condorcet-Eigenschaft und Fehler-Tests aus der Prüfung.

## Was es nicht tut

- Es speichert nichts und weiß nicht, wer abgestimmt hat. Anonymität und „eine Stimme je Person“ sind Aufgabe der Urnen-Bibliothek `fs-ballot`.
- Wer abstimmen darf, die Mindestgruppe und die Frist stehen nicht hier. Das Programm, das die Bibliothek nutzt, legt sie vor der Abstimmung fest.
- Keine Sitzverteilung (Mehrfach-Sieger-Verfahren), keine Verhältniswahl.

## Teil von FreeSynergy

FreeSynergy ist eine Familie von Programmen, die für alle frei und für immer frei sind und deine Daten bei dir lassen. Dokumentation, Manifest und Gesamtplan liegen in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation); die Leseversion ist <https://freesynergy.github.io/fs-documentation/>.

## Für Entwickelnde

- Workspace-Crate: `fs-tally`. Einstiege: `evaluate` und `evaluate_with_held_back`; jedes Verfahren ist eine Strategie hinter dem Trait `DecisionMethod`.
- Lizenz: MIT OR Apache-2.0. Claude (Anthropic) hat beim Schreiben geholfen; die Arbeit wird durch Tests und eine unabhängige Prüfung abgesichert.
- Herkunft: aus dem Crate `fs-forms-methods` von [fs-forms](https://github.com/FreeSynergy-Net/fs-kernel-forms) umgezogen (eigener Code, mit den Tests).
