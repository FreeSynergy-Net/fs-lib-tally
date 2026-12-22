# Changelog

Version = tag; all crates of the workspace carry the same version (ADR 0064, number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## Unreleased

- Changed (AI-written, Claude Sonnet 5.5, C9; move 6 pin round): feature `condition` now builds on `fs-kernel-types` 0.2.5 and `fs-kernel-interfaces` 0.8.6 (the crates `fs-types` and `fs-interfaces` are retired names); the Rust paths in the condition code and its tests follow. The leaves and the counting are unchanged. `fs-kernel-registry` moves to 0.8.6 with them (one family).

## 0.4.0

### English

- New feature `condition`: the leaves `tally.passed` (the method named a winner; with `choice`, that one) and `tally.consensus` (every counted ballot is for a winner; an empty ballot is no voice against) as conditions of the interface contract, read from the facts `condition::facts` makes of a result. The caller says whether the count is closed: a running count is `Open`, a closed one without a winner is `No` (`Open` while answers are held back). A ranking or scores do not say who is "for", so consensus stays `Open` there.
- New field `Tally::tie` with the new type `Tie` (and `Tally::with_tie`): the winners at the cut line that are more than the places left there, and how many are left. `Tally::new` makes all winners tied for one place when there is more than one; consent never ties, each choice without an objection passes on its own. A tied choice has not passed; a winner above the cut has, and `tally.passed` with it says `Yes`. Without `choice`, and for `tally.consensus`, a result with a tie is undecided.
- New argument `places` (default 1) for plurality, approval, score, Borda and systemic consensing: the best so many pass. A place after the best total needs a total above zero (systemic consensing ranks resistance, there every place is filled). New error `InvalidPlaces`. Approval with equal leaders and one place is a tie, also where more than half approve each.
- BREAKING (0.x): follows the interface contract 0.6.0 (`fs-interfaces`, `fs-kernel-registry`): a maker of a leaf takes a `Bound`, the `about.tally.` facts are given to `ConditionSpec::about` (a stored condition that carries one is refused). `condition::facts` and `condition::register` keep their form; their types are those of the contract 0.6.0.
- New feature `lots`: lot orders every participant can check, rule `lot.sha256.v1`, the seed comes from the caller. `lot` (without putting back) and `chance` (with putting back) behind the trait `LotOrder`; new error `InvalidLot`. For a tie the candidates are `Tie::choices` and the number is `Tie::places`. Uses `sha2`.
- Written with the help of Claude (Anthropic).

### Deutsch

- BRUCH (0.x): folgt dem Schnittstellen-Vertrag 0.6.0 (`fs-interfaces`, `fs-kernel-registry`): wer ein Blatt baut, bekommt ein `Bound`, und die Fakten `about.tally.` gehen über `ConditionSpec::about`.
- Neues Feature `condition`: die Blätter `tally.passed` (das Verfahren nennt einen Sieger; mit `choice` diesen) und `tally.consensus` (jeder GEZÄHLTE Stimmzettel ist für einen Sieger; ein leerer ist keine Gegenstimme) als Bedingungen des Vertrags, gelesen aus den Angaben von `condition::facts`. Der Aufrufer sagt, ob die Zählung geschlossen ist: laufend `Open`, geschlossen ohne Sieger `No` (`Open`, solange Antworten zurückgehalten werden); bei Rangfolge oder Punkten bleibt der Konsens `Open`. Neues Feld `Tally::tie` mit dem neuen Typ `Tie` (und `Tally::with_tie`): welche Sieger an der Schnittlinie gleichauf liegen und wie viele Plätze dort noch frei sind. Wer darüber liegt, hat bestanden (`tally.passed` mit ihm: `Yes`), wer gleichauf liegt, nicht; ohne `choice` und für den Konsens ist ein Ergebnis mit Gleichstand nicht entschieden. `Tally::new` setzt bei mehr als einem Sieger alle gleichauf für einen Platz, Consent nie. Neues Argument `places` (Standard 1) für Plurality, Approval, Score, Borda und systemisches Konsensieren; ein weiterer Platz braucht eine Summe über null (außer beim Konsensieren); neuer Fehler `InvalidPlaces`. Neues Feature `lots`: nachprüfbare Losreihenfolge nach `lot.sha256.v1`, der Startwert kommt vom Aufrufer; `lot` (ohne Zurücklegen) und `chance` (mit Zurücklegen) hinter dem Trait `LotOrder`, neuer Fehler `InvalidLot`. Folgt dem Vertrag 0.6.0 (`fs-interfaces`, `fs-kernel-registry`): ein Maker nimmt ein `Bound`, die `about.tally.`-Angaben gehen an `ConditionSpec::about`. Geschrieben mit Hilfe von Claude (Anthropic).

## 0.3.0

### English

- BREAKING (0.x): `DecisionMethod::accepts(&Ballot) -> bool` is gone; `check(&Arguments, choices, &Ballot) -> Result<()>` takes its place and says why a ballot is refused (form, unknown choice, a choice twice, the range of the method). `evaluate` and `evaluate_with_held_back` call it for every ballot, also for a method of another crate.
- New method `availability` (date poll): a score per time window, 0 = No, 1 = If needed, 2 = Yes. The suggestion follows the rule of `best_window` (at most one winner), the value of a window is its commitments.
- BREAKING: the enum `Answer` is gone; `count_answers` takes scores and returns `Result<AnswerCount>` (any other number is refused). `best_window` is unchanged.
- Written with the help of Claude (Anthropic).

### Deutsch

- BRUCH (0.x): `DecisionMethod::accepts` ist weg; an seiner Stelle sagt `check(&Arguments, Auswahl, &Ballot) -> Result<()>`, warum ein Stimmzettel abgelehnt wird (Form, unbekannte Auswahl, Auswahl doppelt, Wertebereich des Verfahrens). `evaluate` und `evaluate_with_held_back` rufen es für jeden Stimmzettel auf. Neues Verfahren `availability` (Terminumfrage): je Zeitfenster 0 = Nein, 1 = Wenn nötig, 2 = Ja; vorgeschlagen wird nach der Regel von `best_window` (höchstens ein Sieger), der Wert ist die Zahl der Zusagen. Das Enum `Answer` ist weg; `count_answers` nimmt Zahlen und liefert `Result<AnswerCount>`. Geschrieben mit Hilfe von Claude (Anthropic).

## 0.2.0

### English

- BREAKING (0.x): the methods are found by their word in a registry (`fs-kernel-registry`). The enum `Method` and the factory `method_for` are gone; `methods()` returns a `Registry<dyn DecisionMethod>` with `approval`, `borda`, `consent`, `instant-runoff`, `majority`, `plurality`, `schulze`, `score`, `supermajority`, `systemic-consensing`. A new method is one object and one `register` call.
- BREAKING: `evaluate` and `evaluate_with_held_back` take the method object and its `Arguments` (new) instead of a `&Method`. `DecisionMethod` requires `Keyed`; `evaluate` and `held_back_can_change` get the arguments; new, with defaults: `check_arguments` (takes none) and `range` (`None`; `Some` for consent and systemic consensing).
- BREAKING: the threshold of a supermajority is the argument `threshold-percent`; `Error::InvalidThreshold` carries an `i64`. New errors `UnknownArgument`, `MissingArgument`.
- The counting itself is unchanged; the existing tests keep their assertions. Users still on `v0.0.1` (`fs-forms-core`) are not touched.
- Written with the help of Claude (Anthropic).

### Deutsch

- BRUCH (0.x): Die Verfahren werden über ihr Wort in einer Registry gefunden (`fs-kernel-registry`). Das Enum `Method` und `method_for` sind weg; `methods()` liefert eine `Registry<dyn DecisionMethod>`. Ein neues Verfahren ist ein Objekt und ein `register`-Aufruf. `evaluate` und `evaluate_with_held_back` bekommen das Verfahrens-Objekt und seine `Arguments`; die Schwelle der Supermajority ist das Argument `threshold-percent` (`InvalidThreshold` trägt `i64`; neu `UnknownArgument`, `MissingArgument`). Neu am Trait: `check_arguments` und `range`. Das Zählen selbst ist unverändert, die bestehenden Tests behalten ihre Aussagen. Wer noch `v0.0.1` pinnt (`fs-forms-core`), ist nicht betroffen. Geschrieben mit Hilfe von Claude (Anthropic).

## 0.1.0

### English

- First version in the registry `freesynergy` (W1, "versions instead of rev pins"; number scheme 0.N.x: appending = x, a break = N). Last tag before: `v0.0.1`. One bundled clean break:
- BREAKING (0.x): `#[non_exhaustive]` on the growing types, so later additions are not breaking: enums `Method`, `Ballot`, `Error`; structs `Tally`, `OptionResult`. Enums: match them with a wildcard arm. Structs: a struct literal no longer compiles outside the crate and patterns need `..`; build `Tally` with `Tally::new(winners, options, note)` and `OptionResult` with `OptionResult::new(choice, value, rank)` (both new), so a `DecisionMethod` of another crate can still return a result.
- Every published package has `publish = ["freesynergy"]` and carries `LICENSE-MIT` and `LICENSE-APACHE` in its own folder (they go into the `.crate`). `repository` names FreeSynergy-Net. No `Cargo.lock` is committed (library); the CI pins are fs-release ec349bdb.
- Written with the help of Claude (Anthropic).

### Deutsch

- Erste Fassung in der Registry `freesynergy` (W1, "Versionen statt rev-Pins"; Zahlenschema 0.N.x). Letzter Tag davor: `v0.0.1`. Ein gebuendelter sauberer Bruch: `#[non_exhaustive]` an den wachsenden Typen (enums `Method`, `Ballot`, `Error`; structs `Tally`, `OptionResult`), also Enums mit einem Platzhalter-Zweig matchen; bei den Structs geht ein Struct-Literal ausserhalb des Crates nicht mehr und Muster brauchen `..`: `Tally::new(winners, options, note)` und `OptionResult::new(choice, value, rank)` (neu) bauen sie, damit ein `DecisionMethod` eines anderen Crates weiter ein Ergebnis liefern kann. Jedes veroeffentlichte Paket hat `publish = ["freesynergy"]` und die Lizenzdateien im eigenen Ordner; kein `Cargo.lock` im Repo; CI-Pins auf fs-release ec349bdb. Geschrieben mit Hilfe von Claude (Anthropic).

### Also in 0.1.0 (was unreleased)

#### English

- **Date poll counting rule sorted in (workflow `geruest-heben`).** The counting rule of the date poll moved here from the frontend of `fs-decisions` (`fs-decisions-simple/src/grid.rs` at 5cd8806; owner decision 2026-11-17: Yes, If needed, No stay apart, no weighting; the suggested window has the most commitments, then fewer "If needed", then the earliest): `src/availability.rs` with `Answer`, `AnswerCount`, `count_answers`, `best_window`, tests in `tests/availability.rs`. Only renamed (`Tally`, `tally`, `best` would clash with the result type of this crate); logic unchanged. It is built and tested: the gates pass in both environments (normal and CI) and in a shallow clone without tags, and the tests turn red under seven mutations of the rule (including one that only a window with "If needed" answers catches). It is not yet a `Method` of the registry and has no ballot form (open talk: make it a `DecisionMethod`).

#### Deutsch

- **Zählregel der Terminumfrage einsortiert (Workflow `geruest-heben`).** Die Zählregel der Terminumfrage ist aus dem Frontend von `fs-decisions` (`fs-decisions-simple/src/grid.rs` bei 5cd8806; Entscheidung des Inhabers 2026-11-17: Ja, Wenn nötig, Nein bleiben getrennt, keine Gewichtung; vorgeschlagen wird das Fenster mit den meisten Zusagen, dann mit weniger „Wenn nötig“, dann das früheste) hierher gezogen: `src/availability.rs` mit `Answer`, `AnswerCount`, `count_answers`, `best_window`, Tests in `tests/availability.rs`. Nur umbenannt (`Tally`, `tally`, `best` stießen mit dem Ergebnistyp dieses Crates zusammen); Logik unverändert. Gebaut und getestet: die Gates laufen in beiden Umgebungen (normal und CI) und in einem flachen Klon ohne Tags grün, und die Tests werden unter sieben Mutationen der Regel rot (darunter eine, die nur ein Fenster mit „Wenn nötig“-Antworten findet). Noch keine `Method` der Registry und keine Stimmzettel-Form (offenes Gespräch: zu einem `DecisionMethod` machen).

## 0.0.1

### English

- First version as a library of its own: the ten counting methods (plurality, majority, supermajority, approval, score, Schulze, instant runoff, Borda, consent, systemic consensing), the four ballot forms, `evaluate`, `evaluate_with_held_back`, `method_for`, the trait `DecisionMethod`.
- Moved unchanged in behaviour from the crate `fs-forms-methods` of fs-forms (own code; the tests moved with it). Renamed: crate `fs-tally`, library `fs_tally`.
- New tests: the Schulze example with 45 voters from the literature, an independent brute-force reference for Schulze against random ballot sets, the Condorcet property.
- Not here on purpose: storage, anonymity, the smallest group, who may vote (those are `fs-ballot` and the program).

### Deutsch

- Erste Version als eigene Bibliothek: die zehn Zählverfahren (Plurality, Majority, Supermajority, Approval, Score, Schulze, Instant Runoff, Borda, Consent, Systemisches Konsensieren), die vier Stimmzettel-Formen, `evaluate`, `evaluate_with_held_back`, `method_for`, der Trait `DecisionMethod`.
- Im Verhalten unverändert aus dem Crate `fs-forms-methods` von fs-forms umgezogen (eigener Code; die Tests sind mitgezogen). Umbenannt: Crate `fs-tally`, Bibliothek `fs_tally`.
- Neue Tests: das Schulze-Beispiel mit 45 Wählenden aus der Literatur, eine unabhängige Referenz-Umsetzung von Schulze gegen Zufalls-Stimmzettel, die Condorcet-Eigenschaft.
- Absichtlich nicht hier: Speicher, Anonymität, Mindestgruppe, wer abstimmen darf (das sind `fs-ballot` und das Programm).
