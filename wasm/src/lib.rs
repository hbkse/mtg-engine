//! WebAssembly bindings for `mtg_engine`: a JSON layer only. Every function
//! takes and returns JSON strings, parses its inputs, calls the engine
//! (`apply`, a `queries` function, `Scenario`, the registry) and serializes
//! the answer; errors are returned as `{ "error": "..." }`. No game logic
//! lives here: a client question is answered in `mtg_engine::queries`.
//!
//! Every card is embedded as data (`catalog`): the engine knows every
//! implemented card and token from the start, and the client reads the
//! index, the sets' manifests and the display data from here too. A build
//! without the `every-card` feature has the same functions and no card: the
//! client loads those a game needs ([`load_cards`], [`card_file`]), and a
//! call that turns out to need another answers `{ "error", "needs_cards":
//! [oracle ids] }` (`"*"`: every card), never as if it didn't exist.
//!
//! Wherever a function takes a state, it takes its JSON, or a reference to
//! one the engine has kept (`kept`): reading a game's JSON takes longer than
//! most answers do, and a client asks many things about each state.

mod catalog;
mod kept;
#[cfg(all(test, feature = "every-card"))]
mod tests;
#[cfg(all(test, not(feature = "every-card")))]
mod tests_some_cards;

use mtg_engine::queries::{self, TargetQuery};
use mtg_engine::registry as cards;
use mtg_engine::scenario::ScenarioSpec;
use mtg_engine::*;
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

/// `value` as the client reads it: a state's cards as whole definitions
/// (`saved_cards::with_definitions_inline`), so the client reads their
/// characteristics; what it sends back loads the same. [`save_state`] gives
/// the saved form.
fn json<T: Serialize>(value: &T) -> String {
    settled(mtg_engine::saved_cards::with_definitions_inline(|| {
        serde_json::to_string(value).expect("serializable")
    }))
}

/// `answer`, unless a card that isn't loaded was looked up to make it: then
/// which.
fn settled(answer: String) -> String {
    match catalog::take_missing() {
        missing if missing.is_empty() => answer,
        missing => serde_json::json!({
            "error": format!("cards not loaded: {}", missing.join(", ")),
            "needs_cards": missing,
        })
        .to_string(),
    }
}

fn err(message: impl std::fmt::Display) -> String {
    json(&serde_json::json!({ "error": message.to_string() }))
}

fn parse<T: for<'de> Deserialize<'de>>(text: &str, what: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|e| format!("invalid {what} JSON: {e}"))
}

/// The answer as JSON, or `{ "error": ... }`.
fn answer<T: Serialize>(result: Result<T, String>) -> String {
    match result {
        Ok(value) => json(&value),
        Err(e) => err(e),
    }
}

/// `f` of the state that `state` is (its JSON, or a reference), as JSON.
fn on_state<T: Serialize>(state: &str, f: impl FnOnce(&GameState) -> Result<T, String>) -> String {
    match kept::state(state) {
        Ok(state) => answer(f(&state)),
        Err(e) => e,
    }
}

/// Keeps a state, and gives the reference to it (a JSON string) that every
/// function takes in place of its JSON, or `{ "error": ... }`. Only the last
/// states used are kept: a function given a reference to another answers
/// `{ "error", "not_kept": true }`, and the client sends the JSON again.
#[wasm_bindgen]
pub fn keep_state(state: &str) -> String {
    match kept::state(state) {
        Ok(state) => settled(json(&kept::keep(state))),
        Err(e) => e,
    }
}

/// The reference to the state the last [`apply`] returned, which is kept as
/// it was returned (its log is that call's); none if it was refused.
#[wasm_bindgen]
pub fn applied_state() -> Option<String> {
    kept::applied()
}

/// A split card's half named in a client call: "Left" or "Right".
fn half_named(half: Option<&str>) -> Result<Option<SplitHalf>, String> {
    match half {
        None => Ok(None),
        Some("Left") => Ok(Some(SplitHalf::Left)),
        Some("Right") => Ok(Some(SplitHalf::Right)),
        Some(other) => Err(format!("no half {other:?} (Left or Right)")),
    }
}

/// Runs as the module is instantiated: puts the embedded cards in the
/// registry, so every implemented card and token is known from the start
/// (without the `every-card` feature, the tokens).
#[wasm_bindgen(start)]
pub fn start() {
    catalog::install();
}

/// Loads a card file (UTF-8 text: [`card_file`]'s, or [`every_card`]'s),
/// beside those loaded before: from now on the engine has its cards.
/// `{ "ok": true }` or `{ "error": ... }`.
#[wasm_bindgen]
pub fn load_cards(file: Vec<u8>) -> String {
    let loaded = String::from_utf8(file)
        .map_err(|e| format!("a card file is UTF-8: {e}"))
        .and_then(catalog::load);
    answer(loaded.map(|()| serde_json::json!({ "ok": true })))
}

/// Whether the engine has every card (or only those loaded).
#[wasm_bindgen]
pub fn has_every_card() -> bool {
    catalog::complete()
}

/// The card file with every card, as UTF-8 text, for an engine built
/// without them; empty in such a build.
#[wasm_bindgen]
pub fn every_card() -> Vec<u8> {
    catalog::every_card().unwrap_or_default().into()
}

/// The card file with what the game of `state` needs: every card in its
/// card table (`GameState::card_table`: the game's cards and all they can
/// bring in) and those of `also` (a JSON list of oracle ids). `null` when
/// that isn't enough: something in the game asks about any card there is
/// (`CardTable::asks_for_any_card`), so it needs every card. Only an engine
/// with every card answers.
#[wasm_bindgen]
pub fn card_file(state: &str, also: &str) -> String {
    on_state(state, |state| {
        let also: Vec<String> = parse(also, "oracle ids")?;
        if state.card_table.asks_for_any_card() {
            return Ok(None);
        }
        let ids = state.card_table.iter().map(|(id, _)| id.to_string());
        catalog::file_for(&ids.chain(also).collect()).map(Some)
    })
}

/// Every implemented card's summary (`queries::CardSummary`), sorted by
/// name (parses every card's definition; [`card_summaries`] takes only
/// some).
#[wasm_bindgen]
pub fn cards() -> String {
    let mut all: Vec<queries::CardSummary> = cards::implemented()
        .into_iter()
        .filter_map(|(id, _)| cards::card(&id))
        .map(|def| queries::card_summary(&def))
        .collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    json(&all)
}

/// The summaries of the implemented cards among `oracle_ids` (a JSON
/// array; other ids, such as tokens' and "unknown", are skipped), in that
/// order, each once.
#[wasm_bindgen]
pub fn card_summaries(oracle_ids: &str) -> String {
    answer(parse::<Vec<String>>(oracle_ids, "oracle ids").map(|ids| {
        let mut seen = std::collections::BTreeSet::new();
        ids.into_iter()
            .filter(|id| seen.insert(id.clone()))
            .filter_map(|id| cards::card(&OracleId::new(id)))
            .map(|def| queries::card_summary(&def))
            .collect::<Vec<_>>()
    }))
}

/// An implemented card's `CardDefinition`, by oracle id.
#[wasm_bindgen]
pub fn card_definition(oracle_id: &str) -> String {
    answer(
        cards::card(&OracleId::new(oracle_id)).ok_or(format!("no implemented card {oracle_id:?}")),
    )
}

/// `{ "<oracle id>": "<name>" }` for every implemented card, in oracle-id
/// order.
#[wasm_bindgen]
pub fn card_index() -> String {
    catalog::index()
}

/// Every set in the data, `[{ "code", "name", "cards", "implemented",
/// "blocked", "excluded" }]` by set code.
#[wasm_bindgen]
pub fn card_sets() -> String {
    catalog::SETS.to_string()
}

/// A set's manifest, `{ "code", "name", "entries": [[collector number,
/// oracle id, status, reason?], ...] }` in collector-number order (status
/// `implemented`, `blocked` with what it needs, `excluded` with why, or
/// `missing`).
#[wasm_bindgen]
pub fn set_manifest(code: &str) -> String {
    match catalog::manifest(code) {
        Some(manifest) => manifest,
        None => err(format!("no set {code:?}")),
    }
}

/// `{ "<token oracle id>": "<name>" }` for every defined token.
#[wasm_bindgen]
pub fn token_index() -> String {
    catalog::TOKEN_INDEX.to_string()
}

/// A token's `CardDefinition`, by token oracle id (what `scenario`'s
/// `permanents` take to put one on the battlefield).
#[wasm_bindgen]
pub fn token_definition(oracle_id: &str) -> String {
    match catalog::TOKENS.get(oracle_id) {
        Some(token) => token.to_string(),
        None => err(format!("no token {oracle_id:?}")),
    }
}

/// What a client shows of every card and token in the data: Oracle text,
/// type line, mana cost, colors, rarity, layout, the sets printing it and the
/// Scryfall id of its default image, `{ "sets": { code: name }, "cards": {
/// oracle id: ... }, "tokens": { token oracle id: ... } }` (the format is
/// `display_data` in `crates/cards/data/build.rs`). A state that names a
/// printing (`CardDefinition::printing`) shows that one instead.
#[wasm_bindgen]
pub fn card_display() -> String {
    catalog::display()
}

/// Builds a `GameState` from a scenario spec (`ScenarioSpec`).
#[wasm_bindgen]
pub fn scenario(spec: &str) -> String {
    answer(
        parse::<ScenarioSpec>(spec, "scenario")
            .and_then(ScenarioSpec::to_scenario)
            .map(|sc| sc.build()),
    )
}

/// Adds a scenario spec's cards and floating mana to an existing state; its
/// turn, step and life settings are ignored (see `Scenario::add_to`).
#[wasm_bindgen]
pub fn scenario_add(state: &str, spec: &str) -> String {
    on_state(state, |state| {
        let spec: ScenarioSpec = parse(spec, "scenario")?;
        spec.check_players(state)?;
        Ok(spec.to_scenario()?.add_to(state))
    })
}

/// A JSON list of oracle ids as cards (`what` names it in errors).
fn parse_cards(text: &str, what: &str) -> Result<Vec<CardDefinition>, String> {
    let ids: Vec<String> = parse(text, what)?;
    let ids: Vec<OracleId> = ids.into_iter().map(OracleId::new).collect();
    cards::deck(&ids).map_err(|id| format!("unknown card {id}"))
}

/// Starts a real game (mulligans and all) from two decks of oracle ids.
#[wasm_bindgen]
pub fn new_game(deck0: &str, deck1: &str, seed: u64, shuffle: bool, mulligans: bool) -> String {
    new_game_with_sideboards(deck0, deck1, "[]", "[]", seed, shuffle, mulligans)
}

/// `new_game` with each player's sideboard, a JSON list of oracle ids
/// (`[]` for none): their cards outside the game (rules 100.4, 400.11a),
/// which wishes and learn can bring in.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn new_game_with_sideboards(
    deck0: &str,
    deck1: &str,
    sideboard0: &str,
    sideboard1: &str,
    seed: u64,
    shuffle: bool,
    mulligans: bool,
) -> String {
    answer((|| {
        let mut config =
            GameConfig::two_player(parse_cards(deck0, "deck")?, parse_cards(deck1, "deck")?)
                .with_sideboard(PlayerId(0), parse_cards(sideboard0, "sideboard")?)
                .with_sideboard(PlayerId(1), parse_cards(sideboard1, "sideboard")?);
        config.seed = seed;
        config.shuffle = shuffle;
        config.mulligans = mulligans;
        GameState::new(config).map_err(|e| e.to_string())
    })())
}

/// `apply(state, action, flags) -> state`, or `{ "error": ... }` for an
/// illegal action (the input state is unchanged, as always). `flags` is an
/// `ApplyFlags` object such as `{"auto_pass":[1]}`; `{}` asks for nothing.
/// The returned state's `log` holds only this call's entries
/// (`log_text`). A definition the action needs that the state's card table
/// lacks (a card named for a choice) is added from the embedded cards
/// (`card_table::apply_with_cards`), so the returned state carries it.
#[wasm_bindgen]
pub fn apply(state: &str, action: &str, flags: &str) -> String {
    kept::set_applied(None);
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        let flags: ApplyFlags = parse(flags, "flags")?;
        let next =
            mtg_engine::apply_with_cards(state, action, &flags, &mtg_engine::card_table::Registry)
                .map_err(|e| e.in_words(state))?;
        let next = Rc::new(next);
        kept::set_applied(Some(kept::keep(next.clone())));
        Ok(next)
    })
}

/// `add_card_definitions(state, definitions) -> state`: the state with
/// these card or token definitions (a JSON list of `CardDefinition`s) in
/// its card table (`GameState::add_card_definitions`), replacing those
/// with the same oracle ids: for a client that supplies cards itself,
/// after an `apply` refused with `MissingCards`. A setup step, not an
/// action.
#[wasm_bindgen]
pub fn add_card_definitions(state: &str, definitions: &str) -> String {
    on_state(state, |state| {
        let definitions: Vec<CardDefinition> = parse(definitions, "definitions")?;
        let mut state = state.clone();
        state.add_card_definitions(definitions);
        Ok(state)
    })
}

/// A state (in either form) as it's saved: each printed card as a
/// reference to its oracle id, resolved from the engine's cards when it's
/// loaded, so a saved state plays the cards as they are then
/// (`saved_cards`). Every function returning a state gives each card's
/// whole definition instead, for the client to read.
#[wasm_bindgen]
pub fn save_state(state: &str) -> String {
    match kept::state(state) {
        Ok(s) => settled(serde_json::to_string(&*s).expect("serializable")),
        Err(e) => e,
    }
}

/// A saved state (in either form) loaded, as the client reads it: every
/// card's definition, the engine's current one for each printed card.
#[wasm_bindgen]
pub fn load_state(state: &str) -> String {
    on_state(state, |s| Ok(s.clone()))
}

/// `queries::acting`: the player the game waits for (`player`, whom the
/// action names) and who decides for them (`decided_by`: another player
/// while they're controlled); `null` once the game is over.
#[wasm_bindgen]
pub fn acting(state: &str) -> String {
    on_state(state, |state| Ok(queries::acting(state)))
}

/// `queries::may_send`: whether `action` is `sender`'s to send. A server
/// asks this before `apply`, which only says whether the action is legal,
/// not who sent it.
#[wasm_bindgen]
pub fn may_send(state: &str, sender: u8, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        Ok(queries::may_send(state, PlayerId(sender), &action))
    })
}

/// `view_for(state, player) -> state`: the game as `player` may see it
/// (`GameState::view_for`): cards they can't see (a library, the other
/// player's hand, a face-down card that isn't theirs) become placeholders
/// that keep their place. For display only; actions go to `apply` with the
/// whole state.
#[wasm_bindgen]
pub fn view_for(state: &str, player: u8) -> String {
    on_state(state, |s| Ok(s.view_for(PlayerId(player))))
}

/// `queries::target_options`: the target specs of what `player` is about
/// to do, each with its legal choices right now: `source` + `ability` for
/// an activated ability, `source` alone for casting that card (with `mode`
/// for a modal spell), or neither for the pending decision that asks for
/// targets. `kicked`, `back_face`, `adventure`, `gift`, `teamwork`: how
/// the card is cast (omitted means no); `modes` (a JSON array): the chosen
/// modes of a spell that chooses several; `half` ("Left" or "Right"): a
/// split card's half; `x`: the X announced; `optional_cost`: its optional
/// additional cost is paid (bargained: some targets exist only then, rule
/// 702.166d); `chosen` (a JSON array of targets): the targets chosen so
/// far, in order, so a spec described by an earlier target ("target land
/// that player controls") lists its options given them (rule 601.2c);
/// `transformed`: cast transformed (with disturb, rule 702.146a), so its
/// back face says what it targets; `cleaved`: cast for its cleave
/// cost (rule 702.148b), so its cleaved text does; `outside`: casting the
/// card of `player`'s sideboard at that index, from outside the game (rule
/// 400.11b; `source` left out); `awaken`: cast for its awaken cost (rule
/// 702.113a), so its land target is asked for too; `bestowed`: cast
/// bestowed (rule 702.103b), targeting a creature to enchant; `fused`: cast
/// as a fused split spell (rule 702.102a), both halves' targets;
/// `overloaded`: cast for its overload cost (rule 702.96b), so its
/// overloaded text ("each" for "target") says what it targets; `splice` (a
/// JSON array of card ids): the cards spliced onto it, in order (rule
/// 702.47d), whose targets are asked for too; `times_kicked` and
/// `repeated` (a JSON array): how often its multikicker and its costs paid
/// any number of times are, for a number of targets that counts them;
/// `mutating`: cast for its mutate cost (rule 702.140a), targeting the
/// creature it will merge with; `paid_with` (a JSON array): what the
/// ability's cost will unattach; `creature_type`: the one named for "choose
/// a creature type" (`TargetQuery` documents each).
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn target_options(
    state: &str,
    player: u8,
    source: Option<u32>,
    ability: Option<usize>,
    mode: Option<usize>,
    kicked: Option<bool>,
    modes: Option<String>,
    back_face: Option<bool>,
    adventure: Option<bool>,
    gift: Option<bool>,
    teamwork: Option<bool>,
    half: Option<String>,
    x: Option<u32>,
    optional_cost: Option<bool>,
    chosen: Option<String>,
    transformed: Option<bool>,
    cleaved: Option<bool>,
    outside: Option<usize>,
    awaken: Option<bool>,
    bestowed: Option<bool>,
    fused: Option<bool>,
    overloaded: Option<bool>,
    splice: Option<String>,
    times_kicked: Option<u32>,
    repeated: Option<String>,
    mutating: Option<bool>,
    paid_with: Option<String>,
    creature_type: Option<String>,
) -> String {
    on_state(state, |state| {
        let query = TargetQuery {
            source: source.map(ObjectId),
            ability,
            mode,
            kicked: kicked.unwrap_or(false),
            modes: match modes.as_deref() {
                Some(text) => parse(text, "modes")?,
                None => vec![],
            },
            back_face: back_face.unwrap_or(false),
            transformed: transformed.unwrap_or(false),
            cleaved: cleaved.unwrap_or(false),
            overloaded: overloaded.unwrap_or(false),
            adventure: adventure.unwrap_or(false),
            gift: gift.unwrap_or(false),
            teamwork: teamwork.unwrap_or(false),
            optional_cost: optional_cost.unwrap_or(false),
            half: half_named(half.as_deref())?,
            x,
            chosen: match chosen.as_deref() {
                Some(text) => parse(text, "chosen")?,
                None => vec![],
            },
            paid_with: match paid_with.as_deref() {
                Some(text) => parse(text, "paid_with")?,
                None => vec![],
            },
            creature_type,
            outside,
            splice: match splice.as_deref() {
                Some(text) => parse(text, "splice")?,
                None => vec![],
            },
            awaken: awaken.unwrap_or(false),
            bestowed: bestowed.unwrap_or(false),
            mutating: mutating.unwrap_or(false),
            fused: fused.unwrap_or(false),
            times_kicked: times_kicked.unwrap_or(0),
            repeated: match repeated.as_deref() {
                Some(text) => parse(text, "repeated")?,
                None => vec![],
            },
        };
        queries::target_options(state, PlayerId(player), &query)
    })
}

/// `queries::can_cast`: whether the card `object` can be cast right now,
/// normally, as its Adventure or as either half of a split card; with
/// `back_face`, casting a modal double-faced card's back face; with `half`
/// ("Left" or "Right"), only as that half. Returns `true` or `false`.
#[wasm_bindgen]
pub fn can_cast(state: &str, object: u32, back_face: Option<bool>, half: Option<String>) -> String {
    on_state(state, |state| {
        let half = half_named(half.as_deref())?;
        Ok(queries::can_cast(
            state,
            ObjectId(object),
            back_face == Some(true),
            half,
        ))
    })
}

/// `queries::can_cast_from_outside`: whether the card `player` owns
/// outside the game at `index` of their sideboard can be cast right now
/// (rule 400.11b: an effect lets them; the cast names it `{"outside":
/// index}`), as `can_cast` says for a card in the game. Returns `true` or
/// `false`.
#[wasm_bindgen]
pub fn can_cast_from_outside(
    state: &str,
    player: u8,
    index: usize,
    back_face: Option<bool>,
    half: Option<String>,
) -> String {
    on_state(state, |state| {
        let half = half_named(half.as_deref())?;
        Ok(queries::can_cast_from_outside(
            state,
            PlayerId(player),
            index,
            back_face == Some(true),
            half,
        ))
    })
}

/// `queries::playable_cards`: every card `player` can play right now, from
/// any zone (hand, graveyards, exile, the command zone, tops of
/// libraries) and from outside the game: `{ cards: [{ object, zone,
/// outside?, kind: "Land" | "Spell", back_face?, label, action }],
/// land_plays: { played, allowed, remaining, label } }`, `allowed` and
/// `remaining` null when any number of lands may be played. `action` is a
/// `GameAction` `apply` accepts; for a card outside the game (`outside`,
/// its sideboard index, rule 400.11b) it names the card `{"outside":
/// index}`.
#[wasm_bindgen]
pub fn playable_cards(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::playable_cards(state, PlayerId(player)))
    })
}

/// `queries::playable_lands`: the same answer as [`playable_cards`] with
/// only the land cards (cheaper: no spell is tried).
#[wasm_bindgen]
pub fn playable_lands(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::playable_lands(state, PlayerId(player)))
    })
}

/// `queries::usable_elsewhere`: every card outside `player`'s hand and the
/// battlefield that they can play or activate an ability of right now:
/// `[{ object, zone, label }]`, `label` what lets them ("Flashback",
/// "From exile").
#[wasm_bindgen]
pub fn usable_elsewhere(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::usable_elsewhere(state, PlayerId(player)))
    })
}

/// `queries::offered_elsewhere`: every card outside `player`'s hand and the
/// battlefield that something lets them play or activate an ability of from
/// where it is, whether or not they can right now: `[{ object, zone, label,
/// now }]`, `label` as in `usable_elsewhere`; `why_not` says what's wanting
/// for one that isn't usable `now`.
#[wasm_bindgen]
pub fn offered_elsewhere(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::offered_elsewhere(state, PlayerId(player)))
    })
}

/// `queries::why_not`: why `player` can't use the card or permanent `object`
/// now, as a short sentence ("Not enough mana", "No legal targets", "You
/// can't play another land this turn"); `null` when they can, and when
/// there's nothing they could do with it.
#[wasm_bindgen]
pub fn why_not(state: &str, player: u8, object: u32) -> String {
    on_state(state, |state| {
        Ok(queries::why_not(state, PlayerId(player), ObjectId(object)))
    })
}

/// `queries::can_activate`: whether `player` can activate ability
/// `ability` of `object` right now. Returns `true` or `false`.
#[wasm_bindgen]
pub fn can_activate(state: &str, player: u8, object: u32, ability: usize) -> String {
    on_state(state, |state| {
        Ok(queries::can_activate(
            state,
            PlayerId(player),
            ObjectId(object),
            ability,
        ))
    })
}

/// `queries::pending_cast`: the pending decision to cast cards as an effect
/// resolves (which cards, whether each can be cast, whether it must be,
/// which cost applies); `null` when none is pending.
#[wasm_bindgen]
pub fn pending_cast(state: &str) -> String {
    on_state(state, |state| Ok(queries::pending_cast(state)))
}

/// `queries::mana_sources`: the untapped mana abilities `player` could
/// activate to pay a cost.
#[wasm_bindgen]
pub fn mana_sources(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::mana_sources(state, PlayerId(player)))
    })
}

/// `queries::triggered_mana_asked`: the color of each mana the triggered
/// mana abilities ("whenever enchanted land is tapped for mana, its
/// controller adds an additional one mana of any color") ask for as
/// `player` activates mana ability `ability` of `source`; `mana_choice` (a
/// JSON `ManaType` or null) and `combination` (a JSON array of them): what's
/// chosen for its own mana.
#[wasm_bindgen]
pub fn triggered_mana_asked(
    state: &str,
    player: u8,
    source: u32,
    ability: usize,
    mana_choice: &str,
    combination: &str,
) -> String {
    on_state(state, |state| {
        let choice: Option<ManaType> = parse(mana_choice, "mana_choice")?;
        let combination: Vec<ManaType> = parse(combination, "combination")?;
        Ok(queries::triggered_mana_asked(
            state,
            PlayerId(player),
            ObjectId(source),
            ability,
            choice,
            &combination,
        ))
    })
}

/// `queries::auto_payment`: `action` (a JSON `GameAction` with a payment)
/// with mana sources that pay for it, the way a client would auto-tap, or
/// `{ "error": ... }` with the engine's reason when no choice works.
#[wasm_bindgen]
pub fn auto_payment(state: &str, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        queries::auto_payment(state, &action)
    })
}

/// `queries::mana_choice`: the ways `action` (a JSON `GameAction` with a
/// payment, everything but its mana chosen) can be paid from the pool, or
/// `null` when they all leave the same mana, or none pays.
#[wasm_bindgen]
pub fn mana_choice(state: &str, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        Ok(queries::mana_choice(state, &action))
    })
}

/// `queries::mana_view`: the mana in `player`'s pool, in its order.
#[wasm_bindgen]
pub fn mana_view(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::mana_view(state, PlayerId(player)))
    })
}

/// `queries::life_payable`: how many symbols of the cost `action` pays may
/// be paid with life, and the words that offer it; `null` when that can't be
/// told yet.
#[wasm_bindgen]
pub fn life_payable(state: &str, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        Ok(queries::life_payable(state, &action))
    })
}

/// `queries::modes_to_choose`: how many modes the modal spell `action` casts
/// chooses, with the costs it names so far, and the words that ask for them;
/// `null` for any other action.
#[wasm_bindgen]
pub fn modes_to_choose(state: &str, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        Ok(queries::modes_to_choose(state, &action))
    })
}

/// `queries::attack_options`: the creatures `player` could declare as
/// attackers now, each with what it may attack (players, planeswalkers,
/// battles).
#[wasm_bindgen]
pub fn attack_options(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::attack_options(state, PlayerId(player)))
    })
}

/// `queries::block_options`: the creatures `player` controls that could
/// block now, whoever declares the blocks, each with the attackers it could.
#[wasm_bindgen]
pub fn block_options(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::block_options(state, PlayerId(player)))
    })
}

/// `mtg_engine_opponent::blocking::opponent_blocks`: how the opponent of a
/// puzzle (player 1) blocks by a fixed policy, when `state` asks them to
/// declare blockers: a list of `BlockDeclaration`, to declare in a
/// `DeclareBlockers` (rule 509.1).
#[wasm_bindgen]
pub fn opponent_blocks(state: &str) -> String {
    on_state(state, |state| {
        mtg_engine_opponent::blocking::opponent_blocks(state)
            .ok_or_else(|| "no blockers to declare".to_string())
    })
}

/// `queries::band_options`: which attackers of `action` (a JSON
/// `DeclareAttackers` being put together) can attack in a band with those
/// in `chosen` (a JSON list of object ids), or `null`.
#[wasm_bindgen]
pub fn band_options(state: &str, action: &str, chosen: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        let chosen: Vec<ObjectId> = parse(chosen, "chosen")?;
        Ok(queries::band_options(state, &action, &chosen))
    })
}

/// `queries::declaration_costs`: what the costs other than mana to declare
/// the attackers or blockers of `action` ask for.
#[wasm_bindgen]
pub fn declaration_costs(state: &str, action: &str) -> String {
    on_state(state, |state| {
        let action: GameAction = parse(action, "action")?;
        Ok(queries::declaration_costs(state, &action))
    })
}

/// `queries::board_view_for`: every permanent's current characteristics,
/// keyed by object id; `viewer`: the player the words about players are
/// for ("protected by you").
#[wasm_bindgen]
pub fn board_view(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::board_view_for(state, viewer.map(PlayerId)))
    })
}

/// `queries::cast_info`: what casting the card `object` asks for beyond
/// targets and mana (and casting it as its Adventure, or each half); with
/// `back_face`, casting a modal double-faced card's back face.
#[wasm_bindgen]
pub fn cast_info(state: &str, object: u32, back_face: Option<bool>) -> String {
    on_state(state, |state| {
        queries::cast_info(state, ObjectId(object), back_face == Some(true))
    })
}

/// `queries::cast_info_from_outside`: `cast_info` for the card `player`
/// owns outside the game at `index` of their sideboard (rule 400.11b).
#[wasm_bindgen]
pub fn cast_info_from_outside(
    state: &str,
    player: u8,
    index: usize,
    back_face: Option<bool>,
) -> String {
    on_state(state, |state| {
        queries::cast_info_from_outside(state, PlayerId(player), index, back_face == Some(true))
    })
}

/// `queries::unlock_options`: the Room doors `player` may unlock now.
#[wasm_bindgen]
pub fn unlock_options(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::unlock_options(state, PlayerId(player)))
    })
}

/// `queries::companion_option`: `player`'s companion, if they may put it
/// into their hand now (rule 116.2g), or `null`.
#[wasm_bindgen]
pub fn companion_option(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::companion_option(state, PlayerId(player)))
    })
}

/// `queries::face_up_options`: the ways `player` may turn each face-down
/// permanent they control face up now.
#[wasm_bindgen]
pub fn face_up_options(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::face_up_options(state, PlayerId(player)))
    })
}

/// `queries::suspend_options`: the cards in `player`'s hand they may
/// suspend now (rule 702.62a).
#[wasm_bindgen]
pub fn suspend_options(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::suspend_options(state, PlayerId(player)))
    })
}

/// `queries::special_actions`: the special actions effects let `player`
/// take (rule 116.2c).
#[wasm_bindgen]
pub fn special_actions(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::special_actions(state, PlayerId(player)))
    })
}

/// `queries::choice_labels`: labels for the options of the pending choice
/// of effects or costs; empty when none is pending.
#[wasm_bindgen]
pub fn choice_labels(state: &str) -> String {
    on_state(state, |state| Ok(queries::choice_labels(state)))
}

/// `queries::pending_description_for`: the pending decision in words (a
/// `DecisionDescription`: its source card, what is decided, more about
/// it), addressed to the player deciding; `null` when none is pending.
/// `viewer`: the player it's shown to, for whom it names only what they
/// may see (none: the whole state).
#[wasm_bindgen]
pub fn pending_description(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::pending_description_for(
            state,
            viewer.map(PlayerId),
        ))
    })
}

/// `queries::request_for`: the pending decision as a `Request`, one form for
/// every decision (who answers, the words, the kind of answer with the legal
/// ones and their limits); `null` when none is pending. `viewer`: as for
/// [`pending_description`].
#[wasm_bindgen]
pub fn request(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::request_for(state, viewer.map(PlayerId)))
    })
}

/// `queries::choice_order`: the order to show `choice_labels` in (option
/// numbers, first shown first: a yes/no's yes first).
#[wasm_bindgen]
pub fn choice_order(state: &str) -> String {
    on_state(state, |state| Ok(queries::choice_order(state)))
}

/// `queries::effects_view`: what to show by the players because no
/// permanent or stack entry shows it (emblems, effects on a player,
/// delayed triggered abilities), an array of `EffectView`; `viewer`: the
/// player the words about players are for ("you").
#[wasm_bindgen]
pub fn effects_view(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::effects_view(state, viewer.map(PlayerId)))
    })
}

/// `queries::log_text`: the log entries of the `apply` call that returned
/// `state` (each call starts the log empty), an array of strings.
/// The game's history is the client's: append each call's entries to what is already shown.
#[wasm_bindgen]
pub fn log_text(state: &str) -> String {
    on_state(state, |state| Ok(queries::log_text(state)))
}

/// `queries::replacement_choice_text`: the replacement-order choices of
/// the last `apply` (`replacement_choices`) in words, an array of
/// `{ event, effects }`.
#[wasm_bindgen]
pub fn replacement_choice_text(state: &str) -> String {
    on_state(state, |state| Ok(queries::replacement_choice_text(state)))
}

/// `queries::stack_view`: the stack, bottom first, an array of
/// `StackItemView` (each spell and ability with its card, name, text and
/// targets in words); `viewer`: the player the words about players are for
/// ("you").
#[wasm_bindgen]
pub fn stack_view(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::stack_view(state, viewer.map(PlayerId)))
    })
}

/// `queries::turn_view_for`: the current step and phase in words, and the
/// turn's phases; `viewer`: the player the words about players are for.
#[wasm_bindgen]
pub fn turn_view(state: &str, viewer: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(queries::turn_view_for(state, viewer.map(PlayerId)))
    })
}

/// `queries::dungeon_view`: `player`'s dungeon in the command zone, its
/// rooms and their venture marker (rule 309.4), or `null`.
#[wasm_bindgen]
pub fn dungeon_view(state: &str, player: u8) -> String {
    on_state(state, |state| {
        Ok(queries::dungeon_view(state, PlayerId(player)))
    })
}

/// `queries::abilities`: the current abilities of an object, with indexes
/// usable in `ActivateAbility`; `x`: the X announced for costs naming X.
/// With `player`, `queries::abilities_for`: as that player would activate
/// them, without those that aren't theirs to activate.
#[wasm_bindgen]
pub fn abilities(state: &str, object: u32, x: Option<u32>, player: Option<u8>) -> String {
    on_state(state, |state| {
        Ok(match player {
            Some(player) => queries::abilities_for(state, ObjectId(object), PlayerId(player), x),
            None => queries::abilities(state, ObjectId(object), x),
        })
    })
}
