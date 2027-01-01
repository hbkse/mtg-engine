# Contributing

The goal is every Magic card, playable exactly by its Oracle text, in two-player games. `cargo run --example coverage` says how far along that is, and `-- --list` names each card that's missing or blocked, and why.

Good first changes: a card that plays wrong (write the test that shows it), a card listed as missing, a rule `rules/SKIPPED.md` lists that a card turns out to need.

## Setting up
Rust, at the version `RUSTUP_TOOLCHAIN` names in `.github/workflows/ci.yml`, and Python 3 for the scripts. For the JavaScript bindings also the `wasm32-unknown-unknown` target and `wasm-pack`.

`cargo test --test engine` should pass from a fresh checkout. Four cores, 16 GB of memory and 30 GB of disk are enough: about three minutes for this first build and as long again for a set's first card tests, then seconds for a card and under a minute after an engine change.

## Layout
- `crates/core`: the engine: rules, state, the card vocabulary, `mechanics/`, `queries/`, the card registry. Its [README](crates/core/README.md) has how to change it. `crates/derive` is its derive macro.
- `crates/cards`: the cards, one file each, in one crate per set, so an edit rebuilds in seconds. Its [README](crates/cards/README.md) has how to write them.
- `crates/testing`: the test harness (`src/lib.rs`, with a cheat sheet at the top) and the engine suite (`tests/engine/`), which plays fixture cards, not the store. `crates/words`: the checks that text the engine hands a client reads as words.
- The root package: a facade over core and cards, the card suite (`tests/cards/`) and the tools (`examples/`).
- `wasm/`: JavaScript bindings, a workspace of its own. JSON in and out, no game logic. Exported names and JSON shapes don't change: clients call them.
- `crates/solver`: an exact solver for "win this turn" puzzles.
- `crates/turbo`: a second, much faster engine for playing many games, for the cards simple enough for it. Its [README](crates/turbo/README.md) has how it's kept the same as core.
- `data/` is Scryfall's card data, `rules/` the numbers of the Comprehensive Rules and the ones left out on purpose, `schema/` generated.

## How it works
- `apply(&GameState, GameAction, &ApplyFlags) -> Result<GameState, InvalidAction>` is the only thing that changes a state. It never mutates its input, and it's deterministic (`state.rng` is the only randomness).
- An action carries everything it needs, costs included (`Payment`). Build actions with the builders (`GameAction::cast(..).targets(..).build()`), never struct literals.
- When a player must choose, the state stops at a `Decision` that a matching action answers.
- `mtg_engine::queries` answers what a client asks (legal moves, costs, labels), built on `apply`'s own checks. A client question is answered there, never in `wasm/`.
- A game carries its card definitions (`GameState::card_table`). Code reached during play reads those, never the registry.

## Rules that don't bend
- **No approximations.** A card the vocabulary can't express exactly is blocked (`crates/cards/src/blocked.rs`), naming the missing primitive and its rule. A card needing a part of the game we don't play (`Exclusion` in `crates/core/src/registry.rs`) is excluded. Open an issue before adding an exclusion category.
- **Two players only.** Spend nothing on behaviour that only shows with three or more, and never block a card over it.
- **Correctness before speed.** Write the straightforward version.
- **The engine is generic.** No engine code names a card, a set or an oracle id.
- **Cite the rule.** Code that implements a rule names its number in a comment. Rules questions are settled from the [Comprehensive Rules](https://magic.wizards.com/en/rules) and the card's rulings.
- **A card's identity is its Scryfall `oracle_id`**, never its name.
- **Every zone change makes a new `ObjectId`** (400.7). Never assume an id survives.
- **The player chooses.** Don't auto-pick unless the rules say the choice doesn't matter. Two exceptions, by design, that never get a `Decision`: the order of simultaneous triggers (`StackEntry::trigger_batch`) and of replacement effects (616.1e; `GameState::replacement_choices`).
- **Every word a player sees comes from the engine**, through the message catalog ([crates/core/README.md](crates/core/README.md)).
- **Comments say what the code can't**, about the code as it is now: no history, no measurements, nothing about who wrote it or how. Name things by content (set, colour, rule topic).
- **Don't paste text from Wizards or anyone else** beyond what the format asks for: no rules document, no rulings, no card images.

## Tests
Bugs are found test-first: write the test, see it fail, fix the engine. Run what the change can affect:
- **A card:** `CARDS_SET=<set> cargo test --test <binary> --test cards_checks -- cards_<set>_<colour>:: card_data:: smoke_all_cards:: queries_agreement::`, where `<binary>` is `python3 scripts/card_test_groups.py binary-of <set>`. While iterating, only the card's own test. `CARDS_SINCE=<commit>` in place of `CARDS_SET` sweeps only the cards whose files changed since then: enough when nothing else did. No engine suite, no clippy over the workspace.
- **The engine:** `cargo test --test engine`, `cargo clippy --all-targets --workspace -- -D warnings`, `scripts/ci/rules-coverage.sh`, `cargo run --example engine_fixtures -- --check`: what CI runs. Then, when it applies:
  - a serialized type changed: `UPDATE_SCHEMA=1 cargo test --test engine -- schema::`, plus a test in `serialization.rs` that older saves still load;
  - an enum gained a variant or a query changed: `cargo build --target wasm32-unknown-unknown` in `wasm/`, and its tests, `cargo test --target x86_64-unknown-linux-gnu`, and the same with `--no-default-features` (the build without the cards, which a client loads: `wasm/src/catalog.rs`);
  - a query, a decision or its words changed: every card played once, `cargo test --config scripts/ci/card-suite.toml --test cards_checks -- smoke_all_cards:: card_data::` (a few minutes; CI runs it over every card the change reaches);
  - cards changed too: the card line above for their sets.
- `cargo fmt --all` before committing.
- Never run `queries_agreement` over every card by hand (hours): a release does.
- A new test goes in an existing test binary. An engine test is a module of `crates/testing/tests/engine/`, by rule topic (`rules_<topic>.rs`). A card test goes in `tests/cards/cards_<set>_<colour>.rs`, registered by `python3 scripts/card_test_groups.py sync`.
- An engine test naming a card the fixtures lack: `cargo run --example engine_fixtures`, and commit what it writes.

## Tools
Each one's header comment has its options.
- `cargo run --example coverage -- --list` (or `--html`): what's implemented, blocked, excluded and missing, by set.
- `cargo run --example rules_coverage`: which rules the code cites. Its header says how to update `rules/index.txt` to a new edition.
- `cargo run -q -p mtg-engine-card-build -- path <card | set>`: where a card's file goes, or a set's missing cards with their paths.
- `python3 scripts/fetch_cards.py --set <code>`, `--tokens <code>`, `--index`: card data from Scryfall.
- `python3 scripts/scan_missing.py [set ...]`: what the missing cards say that no card in the store says yet.
- `python3 scripts/coverage_gaps.py <export dir>`: which mechanics the missing cards need. `python3 scripts/card_lints.py <export dir>`: which definitions look wrong. The export is `cargo run --example export_cards -- <dir>`.
- `cargo run --release -p mtg-engine-solver --features jemalloc --example random_games -- <seconds> <seed>`: random games with cards of every set, each state checked against rules that always hold (no card lost, no token in a graveyard, no creature left with lethal damage).
- `cargo run --release -p mtg-engine-solver --features jemalloc --example fuzz -- <seconds> <seed> <out dir>`: random play from random positions, looking for panics, moves the queries list and `apply` refuses or the other way round, slow queries and saves that don't load; with `WORDS=1`, for text that's blank or put together wrong. What it finds it keeps in the folder, and `--example slow` times one of those.
- `cargo run --release -p mtg-engine-solver --features jemalloc --example payments -- <seconds> <seed> <out dir>`: whether the payment found for one card leaves the mana for another.
- `cargo run --release -p mtg-engine-turbo --example turbo_games -- compare <export dir> <set> <seconds> <seed>`: random games of a set's cards on turbo and on core at once, every choice and the whole state compared. `--example turbo_positions -- find <export dir> <seconds> <seed>` does it from small positions with cards of every set.
- `cargo run --release -p mtg-engine-solver --features jemalloc --example random_positions -- <count> <first seed> <data/sets/xxx.json>... > <out>`: random two-player positions of a set's cards and moves from each, with every answer and the table after every move, for another rules engine to play the same. Where the two differ, the Comprehensive Rules say which is wrong.
- `cargo run --release -p mtg-engine-solver --example scripts -- <tests.jsonl> [name...] > <out>`: scripted tests (setup, moves, answers in order, what must hold), such as another rules engine's own, played here. Its first lines say how one is written.
- `cargo run --release -p mtg-engine-solver --features jemalloc --example boards -- <boards/rules.json> > <out>`: plays the 305 rules boards of the open [MAS benchmark](https://github.com/wylieconlon/mas-benchmark), whose own `score/boards.py rules <out>` says which end as the rules have it: answers written by others, compared with other engines'. All those for two players without Commander rules must be right.

## CI and releases
A pull request, or a push to main that touches code, runs the light checks (`.github/workflows/ci.yml`): the engine's checks, the test files of the cards the change reaches, those cards played once, and `queries_agreement` over the cards whose own files changed (when more than 1,000 did, that's left to the release: run `smoke_all_cards` over them yourself, with `CARDS_SINCE`, which checks for leaks of hidden information). Docs and scripts alone run nothing. A release (`publish.yml`) is started by hand by the maintainer: it runs `queries_agreement` over every card, publishes the npm package and tags the commit.

By contributing you agree that your contribution is licensed under this project's [MIT license](LICENSE).
