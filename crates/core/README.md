# Changing the engine

## Adding vocabulary
- **Express it with what exists first.** A card is a composition of `Effect`, `Amount`, `Condition`, `Trigger`, `StaticAbility`, `Cost`, `ObjectFilter` and `EventFilter`. Generalise a variant before adding a parallel one.
- **A new piece models the rule, not the card that needed it:** an X with a minimum where the rules allow one, all damage as well as combat damage, a spell on the stack as well as a permanent. Name it after the rule. Vocabulary only as wide as its first card blocks the next one.
- **Give a new field a default** through its builder and `#[serde(default)]`, so existing cards keep compiling and older saves keep loading.
- **What happened** is a `GameEvent`, fired at the one place it happens. Never a per-turn tracker field.
- **"Can't" and "instead"** are written over the same `ProposedEvent`: `StaticAbility::Cant` forbids it (`GameState::cant_happen`), `StaticAbility::Replace` changes it.
- **An effect that gives a rule** ("this turn, ...", "until your next turn, ...") is that static ability with a duration, never an effect of its own: `Effect::player_gets`, and `Effect::rule_about` for one about particular objects.
- **What an instruction does** is in `engine/resolve/effects/<topic>.rs`; `engine/resolve/effects.rs` says which follows each `Effect`.
- **A keyword or mechanic** is one module, `src/mechanics/<name>.rs`, citing its rule. Most are builders over existing primitives. One that changes how the game works uses the extension points in `mechanics/mod.rs`.
- **What a trigger or replaced event is about** is `Roles` (`state/resolving.rs`), named `Triggering` and `TriggeringOther`, never a target number.
- **What an instruction did** is read by name (`name.rs`: `Effect::named`, `Objects::named`, `Amount::named`), never as "the last thing moved". A new instruction whose result later text can refer to records it where `start_naming` clears it, and what the engine hands a `then` is a name in `Name::GIVEN`.
- **References** (`IsTarget`, `Called`, "this") are judged with who asks (`engine/asker.rs`), never written into a copy of the filter first. In a debug build one asked with nothing to refer to panics.
- **What outlives its resolution** (a delayed trigger, a duration, a permission) is stored through `ctx.capture`, the one place its references are fixed (608.2h, 603.7c, 611.2c; `engine/resolve/capture.rs`). Later arrivals are still covered (611.2c), and an object is a new one after each zone change (400.7). Test them there.
- **A new type a card's words can hold** derives `mtg_engine_derive::Walk` (`walk.rs`): anything that looks through a definition is a visitor there, not a match over variants.
- **The queries' matches over engine enums have no `_` arm** on purpose: a new variant fails to compile until someone decides what a client needs.
- A piece that would be a whole subsystem for one card isn't built: block the card.
- A rule left out on purpose is listed in `rules/SKIPPED.md` with its reason; CI checks the list.

## Moving objects
Every zone change goes through `zones::move_object`, the only place a `GameEvent::ZoneChange` is fired, recorded with how the object last existed (`last_known`). Readers match events through `engine::history`, which judges an event that looks back in time by that record (603.10a). Never move an object any other way. A new way to move cards adds its row to `rules_zone_change_events.rs`.

## Asking
A choice is asked where it comes up, with `ask` (`engine/ask.rs`), from anywhere: write the code as if the answer came back at once. When nobody has answered yet it returns `None`: return, and what the action did so far is thrown away. The answer runs the action again from its start. So nothing keeps where it stopped, and an action must do the same each time. Only the choices that begin an action of their own (mulligans, declaring attackers and blockers) are left pending in the state. `queries::request` says who is asked, in what words, and which answers are allowed; debug builds compare it with what `apply` accepts.

## What a player may see
- **A card's name goes into the log through `name_arg`**, which knows who may read it. A card revealed or looked at is `visibility::show`n: that names it in the log too.
- **A question tells the other player it was asked.** Ask it whatever the hidden card is, or its being asked says what the card is (`Decision::RevealDrawn`).
- **A decision listing cards that may be hidden** is added to `asked_about` (visibility.rs).
- Every `apply` of a debug build checks both players' views and queries (`visibility::check`): they name no hidden card, and don't change when the hidden cards do. A new query with a viewer goes in its `answers`. The every-card sweeps turn it off (`visibility::unchecked`): it takes many times longer than the action. `smoke_all_cards` keeps it with `CARDS_SINCE`.

## Costs
Each kind of cost is described once, in `CostPayer::part` (`engine/costs.rs`): what the payment must name for it, and what paying it does. Mana is added up apart (`total_cost`), and `queries/costs.rs` says what a player could name.

## Words
Every string a client shows comes from the message catalog (`src/i18n/en/<topic>.ftl`): `tr!("id", value = ..)`, or `msg!` for one kept in the state. Never `format!`, and never words joined around a message. A new `Decision`, `EffectChoice`, cost or cast option ships with its text (`queries/decision_words.rs`) and labels (`queries/decisions.rs`) in the same change.

## Saved states
- `GameState` stays `Serialize + Deserialize + PartialEq`, and serialized types derive `JsonSchema`; their doc comments are the interface documentation.
- A printed card is saved as a reference to its oracle id, so old saves play current definitions (`saved_cards.rs`).
- The rules read `GameState::history`, never the log.

## Performance invariants
The caches in `layers.rs` and `shared.rs` are only sound while these hold:
- The layers' results are kept from one state to the next until something they read has changed. `reads.rs` says what each `StaticAbility`, `Condition`, `Predicate` and `Amount` reads, and which part of the state each field is; `Parts::ANY` is always right, only slower. In tests what's kept is compared with a fresh result (`layers::check_memo`).
- Shared cards (`Arc<CardDefinition>`) and `Shared<T>` change only through `Arc::make_mut` / `DerefMut` or by assigning a new value, never by interior mutability.
- Code that reads many objects opens one layer session (`s.layer_session()`) and uses `characteristics_arc` and `ability_list`. A session is never open while the state changes.
- `triggers::fire` decides which abilities trigger, then queues them. Queueing changes nothing a trigger condition reads.
- A new way to grant a static ability is listed in `could_have_static` / `granted_abilities`, or `active_statics` skips it.
