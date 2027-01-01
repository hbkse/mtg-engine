# mtg-engine

A Magic: The Gathering rules engine in Rust, built from the Comprehensive Rules. It plays more than 32,000 cards, each exactly by its Oracle text, in two-player games: every paper card made for them, but for the kinds listed under [What it doesn't do](#what-it-doesnt-do).

The public interface is one function:

```rust
apply(&state, action, &flags) -> Result<GameState, InvalidAction>
```

`GameState` is a plain, serializable value. `apply` never mutates its input: you get the next state, or an error saying why the action is illegal. When the rules need a player's choice, the state stops at a pending `Decision`. Cards are data too: a `CardDefinition` is a tree of abilities and effects the engine interprets.

```sh
cargo run --example demo                 # plays a scripted game
cargo run --example coverage             # how many cards of each set are implemented
cargo run --example coverage -- --html   # the same as a page: target/coverage.html
cargo test --test engine                 # the rules' tests
```

`examples/demo.rs` shows how to drive a game from Rust. `wasm/` has the JavaScript bindings. [CONTRIBUTING.md](CONTRIBUTING.md) has the layout, how the engine works and how to change it.

## What it doesn't do
- Games of three or more players, and the formats that need them.
- Ante, subgames, and flipping cards onto the table. The coverage tool names each card this leaves out.
- Cards for other kinds of play: acorn and silver-bordered cards, playtest and digital-only cards, stickers, tickets, Attractions, conspiracies, planes, schemes and Vanguard. The Unfinity cards that are legal in Vintage and need none of these are in. A card about the draft is in, and plays as if no draft came before the game.
- Deck building, match-making, an AI opponent, or a user interface: it only knows the rules. `crates/solver` finds a win this turn from a given position, for puzzles. `crates/turbo` plays games much faster, with the cards simple enough for it, for programs that need millions of them.

## Clients and servers

Any client drives the engine the same way: `apply` for moves, `mtg_engine::queries` for what to show and offer (in JavaScript, the same names from `wasm/`, where a state is its JSON, or for speed a reference to one the engine keeps: `keep_state`, `applied_state`). The engine holds one whole game state and doesn't know who is asking, so a server that seats people at a game does this:

- **Keep the whole state on the server.** Send each person `GameState::view_for(player)`, never the state itself. The view hides the cards that player can't see, the order of libraries, the random generator and, in the log, the names of cards they don't know. It also shows what a player they control sees (rule 724.4).
- **Answer their queries from the whole state**, with that player as the viewer (`request_for`, `turn_view_for`, `stack_view`), and read them the log of their view (`log_text(&state.view_for(player))`).
- **Check who sent an action** with `queries::may_send(state, sender, action)` before `apply`, which only says whether the action is legal.
- **Ask `queries::acting` whose move it is.** `player` is the player the rules name, and the action names them too. `decided_by` is the person to ask. They differ only while one player controls another (rule 724).

## Legal

The code is under the [MIT license](LICENSE).

mtg-engine is unofficial Fan Content permitted under the Fan Content Policy. Not approved/endorsed by Wizards. Portions of the materials used are property of Wizards of the Coast. ©Wizards of the Coast LLC.

Card names and card text belong to Wizards of the Coast, wherever they appear in this repository, and the MIT license doesn't cover them. Card data comes from [Scryfall](https://scryfall.com), which doesn't endorse this project. No logos, mana symbols or card images are included.
