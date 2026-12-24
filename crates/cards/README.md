# Writing cards

- **Write from the Oracle text in `data/`**, never printed text or memory.
- **One file per card**, however many sets print it. `cargo run -q -p mtg-engine-card-build -- path <card | set>` says where; the home set is often not the set you're adding. A placed file never moves. The build regenerates the crate's `src/lib.rs`: commit it, never edit it.
- **A card file** quotes the Oracle text in a comment, then has `pub fn card() -> CardDefinition`. Copy the shape of a similar card: grep the store for the Oracle wording. `schema/engine.d.ts` lists the whole vocabulary, and builders cards share are in `helpers/src/lib.rs`.
- **Tokens** are defined once each, in `tokens/src/defs/<constant>.rs`, and made with `token("<set>", token_ids::X)`. Fetch the set's tokens if the constant is missing. "Create an A token and a B token" is one instruction: `Effect::create_together(vec![..])`; "create an A token, then create ..." is a sequence. Only a token Scryfall doesn't have is built inline.
- **Blocked and excluded** cards go in `src/blocked.rs` and `src/excluded.rs`. Word the same missing primitive the same way each time.
- **A missing word never blocks a card.** A new counter kind gets its `counter-<kind>` message in `crates/core/src/i18n/en/describe.ftl` and `languages/ja/describe.ftl` (`localization::` checks both, and the card checks don't run it).
- `MISTAKES.md` lists mistakes real cards had that no compiler or test catches: check your cards against it.

## Adding a set
Take the sets of a block together: they share their mechanics.
1. **Data:** `python3 scripts/fetch_cards.py --set <code>` and `--tokens <code>` (`--index` first if the set is newer than the index). New token data can rename older tokens' constants: `cargo run -q -p mtg-engine-card-build -- rename-tokens HEAD` follows them.
2. **Sort:** `python3 scripts/scan_missing.py <code>...` prints the lines of text unlike anything in the store, the least familiar first.
3. **Engine pieces first**, for the whole block, test-first: each engine change rebuilds every set and needs the full checks.
4. **The other cards in batches of 50 to 100**, one build per batch. `python3 scripts/card_text.py --missing <code>` prints each card's text, rulings, file, and for each line the card that says the most similar thing. Test both branches of a choice, the refused cases, and each ruling that describes game behaviour.
5. **Then read every new card against its text and rulings, line by line:** who chooses and when, "target" or not, "may", once or per object, what "it" and "that player" are, durations, zero and X. A suspicion is a test first, and a bug found is searched for in the older cards.
6. **Check** as [CONTRIBUTING.md](../../CONTRIBUTING.md) says, with `CARDS_SINCE` when only cards changed.
