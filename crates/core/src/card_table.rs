//! The game's card table (`GameState::card_table`): every card definition
//! a game may need while it's played, by oracle id, so that [`apply`]
//! depends on its inputs alone and never on a process-wide card source.
//!
//! What's in it: the cards of the game (each player's cards in every zone,
//! their sideboards) and everything those can bring into the game, found by
//! [`CardDefinition::references`]: the tokens a card creates, a card it
//! names (rule 201.4: "create a token that's a copy of a card named ...",
//! 111.11), a meld card's partner and combined back face (701.42, 713.1),
//! and what the game's rules bring in for a card's instruction (the
//! dungeons a venture chooses from, 309.2a; declared by the mechanic,
//! `crate::mechanics::brings_in`). Each definition is shared (`Arc`), and
//! the table itself is copy on write ([`Shared`]), so a state's copies
//! share it.
//!
//! Setup builds it: [`Scenario`], [`GameState::new`] and loading a saved
//! state complete it from a [`DefinitionSource`] (the registry, [`Registry`]) as
//! the closure of the game's cards over their references
//! ([`GameState::complete_card_table`]). During play nothing else is
//! consulted: when the rules need a definition the table doesn't have (a
//! state built some other way, or a choice naming any card in existence:
//! "choose a nonland card name", 201.4a, must judge the named card),
//! `apply` refuses with [`InvalidAction::MissingCards`] naming the oracle
//! ids, before changing anything; the client adds them
//! ([`GameState::add_card_definitions`], a setup step, not an action) and
//! tries again, which [`apply_with_cards`] does from a card source. Names
//! aren't definitions: a card name may be chosen whatever the table holds
//! (`registry::card_name`); only judging or making the named card needs
//! its definition.
//!
//! [`apply`]: crate::apply
//! [`Scenario`]: crate::scenario::Scenario
//! [`InvalidAction::MissingCards`]: crate::error::InvalidAction::MissingCards

use crate::action::{ApplyFlags, GameAction};
use crate::card::{CardDefinition, OracleId, Printing};
use crate::error::InvalidAction;
use crate::shared::Shared;
use crate::state::GameState;
use serde::Serialize;
use serde::ser::{self, Serializer};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

/// The definitions a game may need, by oracle id (cards and tokens).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardTable(Shared<Definitions>);

#[derive(Clone, Debug, Default)]
struct Definitions {
    by_id: BTreeMap<OracleId, Arc<CardDefinition>>,
    /// `CardTable::reads_graveyard_order`, worked out from `by_id` when
    /// it's first asked for.
    reads_graveyard_order: OnceLock<bool>,
    /// `CardTable::asks_damage_this_game`, likewise.
    asks_damage_this_game: OnceLock<bool>,
    /// `CardTable::asks_upkeeps_this_game`, likewise.
    asks_upkeeps_this_game: OnceLock<bool>,
    /// `CardTable::adds_to_mana`, likewise.
    adds_to_mana: OnceLock<bool>,
    /// `CardTable::asks_what_made_mana`, likewise.
    asks_what_made_mana: OnceLock<bool>,
    /// `CardTable::has_target_of_opponents_choice`, likewise.
    has_target_of_opponents_choice: OnceLock<bool>,
    /// `CardTable::says`, likewise.
    abilities: OnceLock<BTreeSet<&'static str>>,
}

impl PartialEq for Definitions {
    fn eq(&self, other: &Self) -> bool {
        self.by_id == other.by_id
    }
}

impl Eq for Definitions {}

impl CardTable {
    /// The definition with this oracle id, if the table has it.
    pub fn get(&self, id: &OracleId) -> Option<&Arc<CardDefinition>> {
        self.0.by_id.get(id)
    }

    pub fn contains(&self, id: &OracleId) -> bool {
        self.0.by_id.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.0.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.by_id.is_empty()
    }

    /// Every definition, by oracle id.
    pub fn iter(&self) -> impl Iterator<Item = (&OracleId, &Arc<CardDefinition>)> {
        self.0.by_id.iter()
    }

    /// Adds `card` under its oracle id (replacing one already there); a
    /// definition without an oracle id isn't kept.
    pub fn insert(&mut self, card: impl Into<Arc<CardDefinition>>) {
        let card = card.into();
        if let Some(id) = card.oracle_id.clone() {
            let table = &mut *self.0;
            table.by_id.insert(id, card);
            table.reads_graveyard_order = OnceLock::new();
            table.asks_damage_this_game = OnceLock::new();
            table.asks_upkeeps_this_game = OnceLock::new();
            table.adds_to_mana = OnceLock::new();
            table.asks_what_made_mana = OnceLock::new();
            table.has_target_of_opponents_choice = OnceLock::new();
            table.abilities = OnceLock::new();
        }
    }

    /// Whether any of the definitions looks at the order of the cards in a
    /// graveyard (`Quantity::CardsAboveIt`, `Quantity::CardsBelowIt`). If
    /// none does, the order cards are put into one together (rule 404.3)
    /// changes nothing, and their owner isn't asked for it.
    pub fn reads_graveyard_order(&self) -> bool {
        *self.0.reads_graveyard_order.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.reads_graveyard_order
            })
        })
    }

    /// Whether any of the definitions looks at the damage dealt this whole
    /// game (`Window::ThisGame`), which is then kept
    /// (`engine::history::begin_turn`).
    pub fn asks_damage_this_game(&self) -> bool {
        *self.0.asks_damage_this_game.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.asks_this_game && walk.asks_damage
            })
        })
    }

    /// Whether any of the definitions looks at the steps that began this
    /// whole game ("your first upkeep"): the upkeeps are then kept
    /// (`engine::history::begin_turn`).
    pub fn asks_upkeeps_this_game(&self) -> bool {
        *self.0.asks_upkeeps_this_game.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.asks_this_game && walk.asks_steps
            })
        })
    }

    /// Whether something in any of the definitions could add to or change
    /// the mana another object's mana ability makes: a triggered mana
    /// ability (rule 605.1b) or a replacement effect (106.12b). If nothing
    /// can, a mana ability makes just the mana it says.
    pub(crate) fn adds_to_mana(&self) -> bool {
        *self.0.adds_to_mana.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.adds_to_mana
            })
        })
    }

    /// Whether anything in any of the definitions has a target "of an
    /// opponent's choice" (`TargetSpec::chosen_by_opponent`).
    pub(crate) fn has_target_of_opponents_choice(&self) -> bool {
        *self.0.has_target_of_opponents_choice.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.target_of_opponents_choice
            })
        })
    }

    /// Whether any of the definitions looks at what produced the mana spent
    /// ("if mana from a Treasure was spent to cast it"), or lets only mana
    /// from some sources be spent (rule 106.3).
    pub(crate) fn asks_what_made_mana(&self) -> bool {
        *self.0.asks_what_made_mana.get_or_init(|| {
            self.0.by_id.values().any(|card| {
                let mut walk = Walk::default();
                let _ = card.serialize(&mut walk);
                walk.asks_what_made_mana
            })
        })
    }

    /// Whether any of the definitions has, gives or speaks of an ability of
    /// this kind (the name of its `Ability` variant).
    pub(crate) fn says(&self, ability: &str) -> bool {
        let all = self.0.abilities.get_or_init(|| {
            let mut walk = Walk::default();
            for card in self.0.by_id.values() {
                let _ = card.serialize(&mut walk);
            }
            walk.abilities
        });
        all.contains(ability)
    }

    /// Whether any of the definitions asks about cards outside the table: has
    /// a player name any card there is (rule 201.4), or looks at the names
    /// of all nonlegendary creature cards (201.2a). Only then can a game
    /// need a card the table doesn't hold.
    pub fn asks_for_any_card(&self) -> bool {
        self.0.by_id.values().any(|card| {
            let mut walk = Walk::default();
            let _ = card.serialize(&mut walk);
            walk.asks_for_any_card
        })
    }

    /// Whether both share one table (then they're equal without looking).
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        Shared::ptr_eq(&a.0, &b.0)
    }

    /// The definitions whose (or one of whose faces' or parts') name is
    /// `name`, in oracle-id order (rules 201.4, 712.16, 709.4a).
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Arc<CardDefinition>> {
        self.0.by_id.values().filter(move |c| {
            c.named_faces()
                .any(|f| f.names().any(|n| n.eq_ignore_ascii_case(name)))
        })
    }
}

/// Where definitions come from when a game is set up or loaded: the card
/// registry ([`Registry`]), another table, or a client's own lookup (any
/// `Fn(&OracleId) -> Option<CardDefinition>`).
pub trait DefinitionSource {
    /// The definition of the card or token with this oracle id.
    fn definition(&self, id: &OracleId) -> Option<CardDefinition>;

    /// The card's printing in `set` (display only), if the source knows.
    fn printing_in(&self, id: &OracleId, set: &str) -> Option<Printing> {
        let _ = (id, set);
        None
    }
}

/// The card registry as a card source: its cards and tokens.
pub struct Registry;

impl DefinitionSource for Registry {
    fn definition(&self, id: &OracleId) -> Option<CardDefinition> {
        crate::registry::card(id).or_else(|| crate::registry::token(id))
    }

    fn printing_in(&self, id: &OracleId, set: &str) -> Option<Printing> {
        crate::registry::printing_in(id, set)
    }
}

impl DefinitionSource for CardTable {
    fn definition(&self, id: &OracleId) -> Option<CardDefinition> {
        self.get(id).map(|c| (**c).clone())
    }
}

impl<F: Fn(&OracleId) -> Option<CardDefinition>> DefinitionSource for F {
    fn definition(&self, id: &OracleId) -> Option<CardDefinition> {
        self(id)
    }
}

impl CardDefinition {
    /// The oracle ids of the cards and tokens this definition can bring
    /// into the game, besides itself: every oracle id its abilities,
    /// faces and parts name (the tokens it creates, 111.1; a card it names,
    /// 111.11; a meld card's partner and combined back face, 713.1), and
    /// the cards the game's rules bring in for its instructions (the
    /// dungeons of a venture, 309.2a: `mechanics::brings_in`).
    pub fn references(&self) -> BTreeSet<OracleId> {
        let mut walk = Walk::default();
        let _ = self.serialize(&mut walk);
        if let Some(own) = &self.oracle_id {
            walk.found.remove(own);
        }
        walk.found
    }
}

impl GameState {
    /// The table's definition of the card or token `id`, or a note that
    /// it's missing (the `apply` call refuses with
    /// `InvalidAction::MissingCards` once it's done).
    pub(crate) fn definition(&mut self, id: &OracleId) -> Option<Arc<CardDefinition>> {
        let found = self.card_table.get(id).cloned();
        if found.is_none() && !self.missing_cards.contains(id) {
            self.missing_cards.push(id.clone());
        }
        found
    }

    /// Adds definitions to the card table (replacing those with the same
    /// oracle ids): a setup step, not a game action, for a client that
    /// fetched the cards an `apply` call said were missing
    /// (`InvalidAction::MissingCards`). What they reference is the
    /// client's to add as well (or [`complete_card_table`]'s, from a card
    /// source).
    ///
    /// [`complete_card_table`]: GameState::complete_card_table
    pub fn add_card_definitions(&mut self, cards: impl IntoIterator<Item = CardDefinition>) {
        for card in cards {
            self.card_table.insert(card);
        }
    }

    /// Completes the card table from `source`: adds each card of the game
    /// it lacks (the source's definition; one the source doesn't have, as
    /// the game holds it, front face up) and then, until nothing new
    /// turns up, each card and token those reference
    /// ([`CardDefinition::references`]). Returns the referenced oracle ids
    /// the source didn't have (tokens defined only inline, by the effect
    /// that creates them, are among them: the game doesn't look those up).
    /// A meld card's combined back face shows the printing of the set its
    /// front face does, when the source knows it.
    pub fn complete_card_table(&mut self, source: &dyn DefinitionSource) -> Vec<OracleId> {
        let mut table = self.card_table.clone();
        let mut queue: Vec<(OracleId, Option<String>)> = vec![];
        let refs = |card: &CardDefinition, queue: &mut Vec<(OracleId, Option<String>)>| {
            let set = card.printing.as_ref().map(|p| p.set.clone());
            queue.extend(card.references().into_iter().map(|id| (id, set.clone())));
        };
        for card in self.game_cards() {
            let Some(id) = card.oracle_id.clone() else {
                // A card without an oracle id (a test card, a token with no
                // Scryfall counterpart) can still bring others in.
                if !card.unknown {
                    refs(card, &mut queue);
                }
                continue;
            };
            if table.contains(&id) {
                continue;
            }
            let entry = source.definition(&id).or_else(|| {
                if card.is_token || card.unknown {
                    return None;
                }
                let mut printed = match card.is_back_face() {
                    true => card.turned_over()?,
                    false => card.clone(),
                };
                // Rule 710.2: a flip card, unflipped.
                if printed.is_bottom_half() {
                    printed = printed.other_half_up()?;
                }
                printed.printing = None;
                Some(printed)
            });
            if let Some(entry) = entry {
                refs(&entry, &mut queue);
                table.insert(entry);
            }
            // After the entry's: the game's card shows its printing, which
            // the references it brings in follow (taken first).
            refs(card, &mut queue);
        }
        // Rule 727.2: whoever has the initiative may venture into Undercity.
        if self.initiative.is_some() {
            queue.push((crate::mechanics::dungeon::UNDERCITY, None));
        }
        let mut missing = BTreeSet::new();
        while let Some((id, set)) = queue.pop() {
            if table.contains(&id) || missing.contains(&id) {
                continue;
            }
            match source.definition(&id) {
                Some(mut card) => {
                    // Display only: a meld pair's combined back face shows
                    // the printing of its front faces' set.
                    if card.is_meld_back_face()
                        && let Some(set) = &set
                    {
                        card.printing = source.printing_in(&id, set);
                    }
                    refs(&card, &mut queue);
                    table.insert(card);
                }
                None => {
                    missing.insert(id);
                }
            }
        }
        self.card_table = table;
        missing.into_iter().collect()
    }

    /// Every card definition the game holds: each object's (the face up,
    /// the printed card under a copy effect, a melded permanent's cards),
    /// the last known information's, and each player's sideboard.
    fn game_cards(&self) -> Vec<&CardDefinition> {
        let mut cards = vec![];
        for o in self
            .objects
            .values()
            .chain(self.last_known.unnoted().values())
            .chain(self.last_known_off_battlefield.unnoted().values())
        {
            cards.push(&*o.card);
            cards.extend(o.original_card.as_deref());
            cards.extend(o.melded.iter().map(|c| &**c));
            cards.extend(o.merged.iter().flat_map(|m| m.cards()));
        }
        for p in &self.players {
            cards.extend(p.sideboard.iter());
        }
        cards
    }
}

/// Applies `action` like [`crate::apply`], adding to the state's card
/// table from `source` each time the rules need a definition it lacks
/// (`InvalidAction::MissingCards`) and trying again: what a client with
/// every card at hand calls (the wasm build, with the registry). Still
/// `MissingCards` when the source doesn't have them either.
pub fn apply_with_cards(
    state: &GameState,
    action: GameAction,
    flags: &ApplyFlags,
    source: &dyn DefinitionSource,
) -> Result<GameState, InvalidAction> {
    let mut with_more: Option<GameState> = None;
    loop {
        let current = with_more.as_ref().unwrap_or(state);
        match crate::apply(current, action.clone(), flags) {
            Err(InvalidAction::MissingCards { cards })
                if !cards.iter().all(|id| current.card_table.contains(id)) =>
            {
                let found: Vec<CardDefinition> = cards
                    .iter()
                    .filter_map(|id| source.definition(id))
                    .collect();
                if found.len() < cards.len() {
                    return Err(InvalidAction::MissingCards { cards });
                }
                let mut next = current.clone();
                next.add_card_definitions(found);
                next.complete_card_table(source);
                with_more = Some(next);
            }
            other => return other,
        }
    }
}

/// Whether `what` (an ability, an effect) could itself add to or change the
/// mana another object's mana ability makes, as `CardTable::adds_to_mana`
/// says of definitions, and whether it speaks of adding mana at all.
pub(crate) fn mana_said(what: &impl Serialize) -> (bool, bool) {
    let mut walk = Walk::default();
    let _ = what.serialize(&mut walk);
    (walk.adds_to_mana_itself, walk.produces_mana)
}

/// The `serde` data model name `OracleId` serializes under, which
/// [`Walk`] recognises.
pub(crate) const ORACLE_ID: &str = "OracleId";

/// A serializer that writes nothing and collects the oracle ids a value
/// holds (each `OracleId` serializes as a newtype struct of that name), and
/// the cards the rules bring in for the enum variants it passes
/// (`mechanics::brings_in`); and whether anything in it looks at the order
/// of a graveyard, this whole game's events, damage dealt, or steps, adds to
/// the mana another object's mana ability makes, or has a target of an
/// opponent's choice.
#[derive(Default)]
struct Walk {
    found: BTreeSet<OracleId>,
    reads_graveyard_order: bool,
    asks_this_game: bool,
    asks_damage: bool,
    asks_steps: bool,
    adds_to_mana: bool,
    /// As `adds_to_mana`, apart from an effect that makes something add to
    /// mana later (`DelayedAt::TapsForManaThisTurn`).
    adds_to_mana_itself: bool,
    produces_mana: bool,
    asks_what_made_mana: bool,
    asks_for_any_card: bool,
    target_of_opponents_choice: bool,
    abilities: BTreeSet<&'static str>,
}

impl Walk {
    fn variant(&mut self, name: &'static str, variant: &'static str) {
        self.found
            .extend(crate::mechanics::brings_in(name, variant).iter().cloned());
        self.reads_graveyard_order |=
            name == "Quantity" && matches!(variant, "CardsAboveIt" | "CardsBelowIt");
        self.asks_this_game |= name == "Window" && variant == "ThisGame";
        self.asks_damage |= name == "EventKind" && variant == "DamageDealt";
        self.asks_steps |= name == "EventKind" && variant == "StepBegan";
        self.asks_for_any_card |= name == "EnterChoiceKind" && variant.ends_with("CardName")
            || variant == "NonlegendaryCreatureName";
        self.asks_what_made_mana |= matches!(variant, "ManaSpentFrom" | "SpendOnlyManaFrom")
            || name == "ManaSpent" && variant == "FromSources";
        if name == "Ability" {
            self.abilities.insert(variant);
        }
        // Whatever looks at a permanent tapped for mana (now, or for the
        // rest of the turn), a mana ability resolving or mana being added.
        // Any other effect that makes mana does it apart from the abilities
        // that pay for something: it's a spell, or it uses the stack
        // (605.1b, 605.5a, 605.5b).
        let itself = matches!(variant, "ColoredManaAdded" | "ManaAbilityResolved")
            || variant.starts_with("TappedForMana")
            || variant == "CausesYouToAddManaOfChosenColor";
        self.adds_to_mana_itself |= itself;
        self.adds_to_mana |= itself || variant == "TapsForManaThisTurn";
        self.produces_mana |= variant == "ProduceMana";
    }
}

#[derive(Debug)]
struct Stop;

impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stopped")
    }
}

impl std::error::Error for Stop {}

impl ser::Error for Stop {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Stop
    }
}

type Done = Result<(), Stop>;

macro_rules! nothing {
    ($($f:ident: $t:ty),* $(,)?) => {
        $(fn $f(self, _: $t) -> Done { Ok(()) })*
    };
}

impl Serializer for &mut Walk {
    type Ok = ();
    type Error = Stop;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    nothing!(
        serialize_bool: bool,
        serialize_i8: i8,
        serialize_i16: i16,
        serialize_i32: i32,
        serialize_i64: i64,
        serialize_u8: u8,
        serialize_u16: u16,
        serialize_u32: u32,
        serialize_u64: u64,
        serialize_f32: f32,
        serialize_f64: f64,
        serialize_char: char,
        serialize_str: &str,
        serialize_bytes: &[u8],
        serialize_unit_struct: &'static str,
    );

    fn serialize_none(self) -> Done {
        Ok(())
    }

    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Done {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Done {
        Ok(())
    }

    fn serialize_unit_variant(self, name: &'static str, _: u32, variant: &'static str) -> Done {
        self.variant(name, variant);
        Ok(())
    }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        value: &T,
    ) -> Done {
        if name == ORACLE_ID {
            if let Ok(serde_json::Value::String(id)) = serde_json::to_value(value) {
                self.found.insert(OracleId::new(id));
            }
            return Ok(());
        }
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Done {
        self.variant(name, variant);
        value.serialize(self)
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Self, Stop> {
        Ok(self)
    }

    fn serialize_tuple(self, _: usize) -> Result<Self, Stop> {
        Ok(self)
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, Stop> {
        Ok(self)
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Stop> {
        self.variant(name, variant);
        Ok(self)
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Self, Stop> {
        Ok(self)
    }

    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Stop> {
        Ok(self)
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self, Stop> {
        self.variant(name, variant);
        Ok(self)
    }
}

impl ser::SerializeSeq for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeTuple for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeTupleStruct for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeTupleVariant for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeMap for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Done {
        key.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Done {
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeStruct for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, name: &'static str, value: &T) -> Done {
        // Written only when they're set.
        self.asks_for_any_card |= name == "all_nonlegendary_creature_names";
        self.target_of_opponents_choice |= name == "chosen_by_opponent";
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}

impl ser::SerializeStructVariant for &mut Walk {
    type Ok = ();
    type Error = Stop;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, name: &'static str, value: &T) -> Done {
        self.asks_what_made_mana |= matches!(name, "spend_only_mana_from" | "mana_from")
            && serde_json::to_value(value).is_ok_and(|v| !v.is_null());
        value.serialize(&mut **self)
    }
    fn end(self) -> Done {
        Ok(())
    }
}
