# mtg-engine-turbo

A second engine, for programs that play a great many games: search, self-play, statistics. It compiles core's card definitions into small tables and plays on a fixed-size state that is changed in place and copied with a `memcpy`.

Core is the one that is right. This one plays only the cards it can do exactly (`cards::Table::add` refuses the others and says why), and `src/lib.rs` lists where it's narrower than the rules on purpose, mostly choices it makes for the player. It knows nothing of who plays: it lists the choices, and the caller picks.

| | |
| --- | --- |
| `cards`, `compile` | the tables, and what makes them out of a `CardDefinition` |
| `state` | the game state |
| `play` | `Game`: the choices, the stack, the turn |
| `both` | a game on both engines at once, compared at every choice |
| `follow` | a game that core runs, with this engine's beside it |

## Use
Everything here reads the cards from a folder that the root package's `export_cards` writes. The first build of that compiles every card, which takes several minutes.

```sh
cargo run --release --example export_cards -- /tmp/export
cargo build --release -p mtg-engine-turbo --examples
target/release/examples/accepted /tmp/export fdn                  # which cards of a set it plays, and why not the others
target/release/examples/turbo_games compare /tmp/export fdn 60 1 # random games against core: seconds, seed
target/release/examples/turbo_positions check /tmp/export crates/turbo/examples/turbo_positions.txt # small positions against core
target/release/examples/turbo_positions find /tmp/export 60 1           # random ones of the cards of every set: seconds, seed
target/release/examples/turbo_games speed /tmp/export fdn 10 1   # how fast it is alone
target/release/examples/numbers /tmp/export fdn                   # the number each card has
```

It's most complete for Foundations (`fdn`), Reality Fracture (`fra`) and Secrets of Strixhaven (`sos`).

## Changing it
- Run `turbo_games compare` for each of those three sets, with a few seeds. A difference is a mistake in one of the two engines; the Comprehensive Rules say which.
- Run `turbo_positions check`, which plays small positions of cards of every set. For a mistake you fix, add one that shows it, under its rule. `turbo_positions find` looks for more; `why` says what core makes of a play it accepts but does not list.
- After a change to core or to the cards of those sets, run it too: CI only compiles this crate.
- A card's number comes from the order the cards are added in and the tokens and texts they bring. Programs keep those numbers, so what `numbers` prints for a set stays as it was, with new ones at the end.
