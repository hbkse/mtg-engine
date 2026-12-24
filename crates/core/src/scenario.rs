//! Build a `GameState` at an arbitrary point in a game, for tests and
//! prepared positions. This bypasses the rules to *set up* a position; playing from it
//! goes through [`crate::apply`] as usual. Cards are named by oracle id and
//! come from the card registry ([`crate::registry`]):
//!
//! ```text
//! use mtg_engine::cards::ids::*;
//! use mtg_engine::*;
//!
//! let p0 = PlayerId(0);
//! let s = Scenario::new()
//!     .battlefield(p0, &[FOREST, FOREST])
//!     .hand(p0, &[BEAR_CUB])
//!     .build();
//! assert_eq!(s.turn.step, Step::PrecombatMain);
//! assert_eq!(s.priority, Some(p0));
//! ```

mod spec;

pub use spec::{ScenarioSpec, ZoneSpec};

use crate::card::{CardDefinition, OracleId, SplitHalf};
use crate::event::{GameEvent, LastKnown};
use crate::ids::PlayerId;
use crate::mana::ManaType;
use crate::object::CounterKind;
use crate::registry;
use crate::state::{Decision, GameState, GameStatus};
use crate::turn::Step;
use crate::zone::Zone;

#[derive(Clone, Debug)]
pub struct Scenario {
    players: usize,
    active_player: PlayerId,
    step: Step,
    turn: u32,
    seed: u64,
    attacked_this_turn: bool,
    creature_died_this_turn: bool,
    creatures_died_this_turn: u32,
    life: Vec<(PlayerId, i32)>,
    turns_taken: Vec<(PlayerId, u32)>,
    speeds: Vec<(PlayerId, u32)>,
    starting_decks: Vec<(PlayerId, u32)>,
    monarch: Option<PlayerId>,
    initiative: Option<PlayerId>,
    day_night: Option<crate::mechanics::day_night::DayNight>,
    mana: Vec<(PlayerId, ManaType, u32)>,
    permanents: Vec<(PlayerId, CardDefinition, bool)>,
    hands: Vec<(PlayerId, CardDefinition)>,
    libraries: Vec<(PlayerId, CardDefinition)>,
    /// Cards and whether they were put there this turn.
    graveyards: Vec<(PlayerId, CardDefinition, bool)>,
    exiled: Vec<(PlayerId, CardDefinition, bool)>,
    command: Vec<(PlayerId, CardDefinition)>,
    sideboards: Vec<(PlayerId, CardDefinition)>,
    companions: Vec<(PlayerId, CardDefinition)>,
    counters: Vec<(PlayerId, OracleId, CounterKind, u32)>,
    attachments: Vec<(PlayerId, OracleId, PlayerId, OracleId)>,
    prepared: Vec<(PlayerId, OracleId)>,
    on_adventure: Vec<(PlayerId, OracleId)>,
    class_levels: Vec<(PlayerId, OracleId, u32)>,
    solved: Vec<(PlayerId, OracleId)>,
    unlocked: Vec<(PlayerId, OracleId, Vec<SplitHalf>)>,
    chosen_players: Vec<(PlayerId, OracleId, PlayerId)>,
    printings_from: Option<String>,
}

impl Default for Scenario {
    fn default() -> Self {
        Self::new()
    }
}

fn def(card: &OracleId) -> CardDefinition {
    registry::listed_card(card).unwrap_or_else(|| {
        if let Some(needs) = registry::blocked_needs(card) {
            panic!("card {card} is blocked: it needs {needs}")
        }
        match registry::excluded_reason(card) {
            Some(reason) => panic!("card {card} is excluded: {}", reason.describe()),
            None => panic!("card {card} is not implemented"),
        }
    })
}

/// A card for a zone other than the battlefield. Rule 713.1b: the combined
/// back face of a meld pair exists only as a melded permanent.
fn card_def(card: &OracleId) -> CardDefinition {
    let def = def(card);
    assert!(
        !def.is_meld_back_face(),
        "{} is the combined back face of a meld pair (rule 713.1b): it exists only as a melded permanent on the battlefield",
        def.name
    );
    def
}

impl Scenario {
    /// Two players, player 0 active in their precombat main phase with
    /// priority and an empty stack, on turn 1, 20 life each, empty zones.
    pub fn new() -> Self {
        Scenario {
            players: 2,
            active_player: PlayerId(0),
            step: Step::PrecombatMain,
            turn: 1,
            seed: 0,
            attacked_this_turn: false,
            creature_died_this_turn: false,
            creatures_died_this_turn: 0,
            life: vec![],
            turns_taken: vec![],
            speeds: vec![],
            starting_decks: vec![],
            monarch: None,
            initiative: None,
            day_night: None,
            mana: vec![],
            permanents: vec![],
            hands: vec![],
            libraries: vec![],
            graveyards: vec![],
            exiled: vec![],
            command: vec![],
            sideboards: vec![],
            companions: vec![],
            counters: vec![],
            attachments: vec![],
            prepared: vec![],
            on_adventure: vec![],
            class_levels: vec![],
            solved: vec![],
            unlocked: vec![],
            chosen_players: vec![],
            printings_from: None,
        }
    }

    /// Every card this scenario places that `set` prints becomes that
    /// printing (see [`crate::Printing`]); the rest keep no printing. Only
    /// what clients show changes, never how the cards play. The printings
    /// come with the compiled cards ([`registry::printing_in`]).
    pub fn printings_from(mut self, set: &str) -> Self {
        self.printings_from = Some(set.to_string());
        self
    }

    /// How many turns `player` has taken this game, the current one
    /// included (rule 500.1). Unset, it's counted from the turn number:
    /// the turns before were taken in turn order, one each, ending with
    /// the active player's current one (on turn 7 with player 0 active,
    /// player 0 has taken 4 and player 1 3).
    pub fn turns_taken(mut self, player: PlayerId, n: u32) -> Self {
        self.turns_taken.push((player, n));
        self
    }

    pub fn players(mut self, n: usize) -> Self {
        assert!(n >= 2);
        self.players = n;
        self
    }

    pub fn active_player(mut self, player: PlayerId) -> Self {
        self.active_player = player;
        self
    }

    pub fn step(mut self, step: Step) -> Self {
        self.step = step;
        self
    }

    /// The game's turn number; each player's turns taken are counted from
    /// it unless given (`turns_taken`).
    pub fn turn(mut self, turn: u32) -> Self {
        self.turn = turn;
        self
    }

    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Rule 508.1: whether the active player has attacked this turn (raid),
    /// recorded as an attack in the turn's history.
    pub fn attacked_this_turn(mut self, attacked: bool) -> Self {
        self.attacked_this_turn = attacked;
        self
    }

    /// Morbid: whether a creature died this turn, recorded as a death in
    /// the turn's history (a nontoken creature of the active player's, so
    /// also their descent, rule 700.11).
    pub fn creature_died_this_turn(mut self, died: bool) -> Self {
        self.creature_died_this_turn = died;
        self
    }

    /// Rule 700.4: how many creatures died this turn (implies morbid).
    pub fn creatures_died_this_turn(mut self, n: u32) -> Self {
        self.creatures_died_this_turn = n;
        self.creature_died_this_turn |= n > 0;
        self
    }

    pub fn life(mut self, player: PlayerId, life: i32) -> Self {
        self.life.push((player, life));
        self
    }

    /// Rule 732.1: it's day or night as the position begins (otherwise
    /// neither); daybound and nightbound permanents get the face that
    /// matches (702.145c, 702.145f).
    pub fn day_night(mut self, day_night: crate::mechanics::day_night::DayNight) -> Self {
        self.day_night = Some(day_night);
        self
    }

    /// The player's speed (rule 702.179); without this they have none.
    pub fn speed(mut self, player: PlayerId, speed: u32) -> Self {
        self.speeds.push((player, speed));
        self
    }

    /// How many cards the player's starting deck had (rule 103.2a);
    /// without this, 0: a position has no deck.
    pub fn starting_deck(mut self, player: PlayerId, cards: u32) -> Self {
        self.starting_decks.push((player, cards));
        self
    }

    /// The player is the monarch (rule 726.1); nothing triggers for it.
    pub fn monarch(mut self, player: PlayerId) -> Self {
        self.monarch = Some(player);
        self
    }

    /// The player has the initiative (rule 727.1); nothing triggers for it.
    pub fn initiative(mut self, player: PlayerId) -> Self {
        self.initiative = Some(player);
        self
    }

    /// Mana floating in the player's pool.
    pub fn mana(mut self, player: PlayerId, mana: ManaType, amount: u32) -> Self {
        self.mana.push((player, mana, amount));
        self
    }

    /// Untapped permanents under `player`'s control, controlled since the
    /// start of the turn (no summoning sickness).
    pub fn battlefield(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.permanents
            .extend(cards.iter().map(|c| (player, def(c), false)));
        self
    }

    /// Tapped permanents under `player`'s control.
    pub fn battlefield_tapped(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.permanents
            .extend(cards.iter().map(|c| (player, def(c), true)));
        self
    }

    /// Double-faced permanents under `player`'s control with their back
    /// faces up (rule 701.27h: transformed), controlled since the start of
    /// the turn.
    pub fn battlefield_transformed(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.permanents.extend(cards.iter().map(|c| {
            let card = card_def(c);
            let back = card
                .turned_over()
                .unwrap_or_else(|| panic!("{} isn't double-faced", card.name));
            (player, back, false)
        }));
        self
    }

    /// Flip cards under `player`'s control, flipped (rule 710.2),
    /// controlled since the start of the turn.
    pub fn battlefield_flipped(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.permanents.extend(cards.iter().map(|c| {
            let card = card_def(c);
            let flipped = card
                .other_half_up()
                .unwrap_or_else(|| panic!("{} isn't a flip card", card.name));
            (player, flipped, false)
        }));
        self
    }

    /// An arbitrary permanent (e.g. a token or an ad-hoc test card).
    pub fn permanent(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.permanents.push((player, card, false));
        self
    }

    /// An arbitrary permanent, tapped.
    pub fn permanent_tapped(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.permanents.push((player, card, true));
        self
    }

    pub fn hand(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.hands
            .extend(cards.iter().map(|c| (player, card_def(c))));
        self
    }

    pub fn card_in_hand(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.hands.push((player, card));
        self
    }

    /// Library cards, top first.
    pub fn library(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.libraries
            .extend(cards.iter().map(|c| (player, card_def(c))));
        self
    }

    /// A card built at runtime below the library cards given so far.
    pub fn card_in_library(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.libraries.push((player, card));
        self
    }

    /// `count` unknown cards (`CardDefinition::unknown`) at the bottom of
    /// `player`'s library, after any known cards.
    pub fn unknown_library(mut self, player: PlayerId, count: usize) -> Self {
        self.libraries
            .extend((0..count).map(|_| (player, CardDefinition::unknown())));
        self
    }

    /// `count` unknown cards in `player`'s hand.
    pub fn unknown_hand(mut self, player: PlayerId, count: usize) -> Self {
        self.hands
            .extend((0..count).map(|_| (player, CardDefinition::unknown())));
        self
    }

    /// Cards in `player`'s graveyard, put there before this turn (like
    /// every card a scenario places).
    pub fn graveyard(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.graveyards
            .extend(cards.iter().map(|c| (player, card_def(c), false)));
        self
    }

    /// An ad-hoc card in `player`'s graveyard, put there before this turn.
    pub fn card_in_graveyard(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.graveyards.push((player, card, false));
        self
    }

    /// An ad-hoc card in exile owned by `player`, exiled before this turn.
    pub fn card_in_exile(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.exiled.push((player, card, false));
        self
    }

    /// An ad-hoc card in the command zone owned by `player` (rule 408.3).
    pub fn card_in_command_zone(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.command.push((player, card));
        self
    }

    /// `player` revealed `card` as their companion before the game (rules
    /// 103.2b, 702.139a): it's in their sideboard, ready to be put into
    /// their hand (the condition isn't checked here; `GameState::new` does).
    pub fn companion(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.companions.push((player, card));
        self
    }

    /// Cards `player` owns outside the game, in their sideboard (rule
    /// 400.11a).
    pub fn sideboard(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.sideboards
            .extend(cards.iter().map(|c| (player, card_def(c))));
        self
    }

    /// An ad-hoc card `player` owns outside the game, in their sideboard
    /// (rule 400.11a).
    pub fn card_in_sideboard(mut self, player: PlayerId, card: CardDefinition) -> Self {
        self.sideboards.push((player, card));
        self
    }

    /// Cards in `player`'s graveyard that were put there this turn ("a
    /// creature card put into a graveyard this turn"), recorded in the
    /// turn's history as put there from the library (milled: not a death or
    /// a discard); each permanent card among them is a descent (rule
    /// 700.11: "if you descended this turn").
    pub fn graveyard_this_turn(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.graveyards
            .extend(cards.iter().map(|c| (player, card_def(c), true)));
        self
    }

    /// Cards in exile owned by `player` (rule 406), exiled before this turn.
    pub fn exile(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.exiled
            .extend(cards.iter().map(|c| (player, card_def(c), false)));
        self
    }

    /// Cards in the command zone owned by `player` (rules 408, 903.6), where
    /// only abilities that say so function (113.6b).
    pub fn command_zone(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.command
            .extend(cards.iter().map(|c| (player, card_def(c))));
        self
    }

    /// Cards in exile owned by `player` that were exiled this turn.
    pub fn exile_this_turn(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        self.exiled
            .extend(cards.iter().map(|c| (player, card_def(c), true)));
        self
    }

    /// Puts `amount` counters of `kind` on the first card (by object id, in
    /// any zone) owned by `player` with the given oracle id. Scenario
    /// permanents skip "enters with counters" replacements, so this is how a
    /// position gets them (except a planeswalker's loyalty and a Saga's one
    /// lore counter, which they start with; these add to them).
    pub fn counters(
        mut self,
        player: PlayerId,
        card: &OracleId,
        kind: CounterKind,
        amount: u32,
    ) -> Self {
        self.counters.push((player, card.clone(), kind, amount));
        self
    }

    /// An Aura or Equipment under `player`'s control, attached to the first
    /// permanent `host_controller` controls with the oracle id `host`
    /// (rule 303.4, 301.5).
    pub fn attached(
        mut self,
        player: PlayerId,
        card: &OracleId,
        host_controller: PlayerId,
        host: &OracleId,
    ) -> Self {
        self.permanents.push((player, def(card), false));
        self.attachments
            .push((player, card.clone(), host_controller, host.clone()));
        self
    }

    /// The first permanent `player` controls with the oracle id `card` has
    /// `chosen` as the player chosen as it entered (rules 614.12a / 607.2d:
    /// "as this enters, choose a player"; without this, its controller's
    /// first opponent).
    pub fn chosen_player(mut self, player: PlayerId, card: &OracleId, chosen: PlayerId) -> Self {
        self.chosen_players.push((player, card.clone(), chosen));
        self
    }

    /// Makes the first permanent `player` controls with the oracle id
    /// `card` (and not prepared yet) prepared (rule 723.3a), with the copy
    /// of its prepare spell in exile (723.3c).
    pub fn prepared(mut self, player: PlayerId, card: &OracleId) -> Self {
        self.prepared.push((player, card.clone()));
        self
    }

    /// Adventurer cards owned by `player` in exile "on an adventure": their
    /// Adventure resolved before this turn, so `player` may cast them from
    /// exile (rule 716.3d).
    pub fn on_adventure(mut self, player: PlayerId, cards: &[OracleId]) -> Self {
        for card in cards {
            let def = card_def(card);
            assert!(def.has_adventure(), "{card} has no Adventure");
            self.exiled.push((player, def, false));
            self.on_adventure.push((player, card.clone()));
        }
        self
    }

    /// Gives the first permanent `player` controls with the oracle id
    /// `card` the level `level` (rule 717.2b; without one it's level 1,
    /// 717.2d).
    pub fn class_level(mut self, player: PlayerId, card: &OracleId, level: u32) -> Self {
        self.class_levels.push((player, card.clone(), level));
        self
    }

    /// Gives the first permanent `player` controls with the oracle id
    /// `card` the solved designation (rule 720.3b: a solved Case).
    pub fn solved(mut self, player: PlayerId, card: &OracleId) -> Self {
        self.solved.push((player, card.clone()));
        self
    }

    /// Gives the first Room `player` controls with the oracle id `card`
    /// whose doors are all locked these doors' unlocked designations (rule
    /// 709.5c); a Room placed otherwise has every door locked.
    pub fn unlocked(mut self, player: PlayerId, card: &OracleId, doors: &[SplitHalf]) -> Self {
        self.unlocked.push((player, card.clone(), doors.to_vec()));
        self
    }

    pub fn build(mut self) -> GameState {
        let names: Vec<String> = (1..=self.players).map(|i| format!("Player {i}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        // Rule 103.4: each player begins the game with 20 life.
        let mut s = GameState::blank(&names, 20, self.seed);
        s.status = GameStatus::InProgress;
        s.turn.number = self.turn;
        s.turn.active_player = self.active_player;
        s.turn.step = self.step;
        // Rule 503.2: a position in a later step of the turn is past its
        // (first) upkeep step.
        s.turn.upkeep_ended = !matches!(self.step, Step::Untap | Step::Upkeep);
        // What already happened this turn, as the turn's history (rule
        // 700.1): an attack, creatures that died.
        if self.attacked_this_turn {
            s.history.this_turn.push(GameEvent::Attacked {
                player: self.active_player,
                attackers: vec![],
                targets: vec![],
                defenders: vec![],
                as_declared: vec![],
                had_to_attack: vec![],
            });
        }
        let deaths = self
            .creatures_died_this_turn
            .max(u32::from(self.creature_died_this_turn));
        if deaths > 0 {
            let mut creature = CardDefinition::creature_token("Creature", &[], &[], 1, 1);
            creature.is_token = false;
            let was = std::sync::Arc::new(
                LastKnown::new(creature.into(), self.active_player, false)
                    .owned_by(self.active_player),
            );
            for _ in 0..deaths {
                s.history.this_turn.push(GameEvent::ZoneChange {
                    object: crate::ids::ObjectId(u32::MAX),
                    from: Zone::Battlefield,
                    to: Zone::Graveyard(self.active_player),
                    player: self.active_player,
                    last_known: Some(was.clone()),
                    cause: None,
                    crafting: None,
                    melded_card: false,
                    resolved: false,
                    sacrificed: false,
                    surveilled: false,
                });
                // Rule 700.11: a creature card put into its owner's
                // graveyard.
                s.history.this_turn.push(GameEvent::Descended {
                    player: self.active_player,
                    card: crate::ids::ObjectId(u32::MAX),
                });
            }
        }
        for p in &mut s.players {
            p.kept_hand = true;
        }
        for (player, life) in std::mem::take(&mut self.life) {
            s.player_mut(player).life = life;
        }
        // Rule 500.1: the turns before this one were taken in turn order
        // (rule 101.4), one each, the active player taking this one: so
        // many turns each player has taken, the current one included,
        // unless the scenario says otherwise.
        let seats = s.players.len() as u32;
        let active_seat = s
            .players
            .iter()
            .position(|p| p.id == self.active_player)
            .unwrap_or(0) as u32;
        let turn = self.turn.max(1);
        for (seat, p) in s.players.iter_mut().enumerate() {
            // Seats after the active one took their last turn that many
            // turns ago.
            let behind = (active_seat + seats - seat as u32) % seats;
            p.turns_taken = if behind < turn {
                (turn - 1 - behind) / seats + 1
            } else {
                0
            };
        }
        for (player, n) in std::mem::take(&mut self.turns_taken) {
            s.player_mut(player).turns_taken = n;
        }
        for (player, n) in std::mem::take(&mut self.speeds) {
            s.player_mut(player).speed = Some(n);
        }
        for (player, n) in std::mem::take(&mut self.starting_decks) {
            s.player_mut(player).starting_deck_size = n;
        }
        s.day_night = self.day_night;
        s.monarch = self.monarch;
        s.initiative = self.initiative;
        let step = self.step;
        let active_player = self.active_player;
        self.place(&mut s);
        // Rules 702.145c-d / 702.145f-g: the werewolves follow it.
        crate::mechanics::day_night::check(&mut s);
        match step {
            Step::DeclareAttackers => {
                s.pending = Some(Decision::DeclareAttackers {
                    player: active_player,
                })
            }
            Step::DeclareBlockers => {
                let defender = s.next_player_in_game(active_player);
                s.pending = Some(crate::engine::turn::blocker_decision(&s, defender));
            }
            _ => s.priority = Some(active_player),
        }
        s
    }

    /// Adds this scenario's cards and floating mana to a copy of an existing
    /// state, leaving its turn, step, life totals, priority and pending
    /// decision alone. New objects get fresh ids after the state's own;
    /// library cards go on the bottom. Like `build`, this is setup that
    /// bypasses the rules: no triggers fire. With a question pending in the
    /// middle of an action, they were there before the action too.
    pub fn add_to(self, state: &GameState) -> GameState {
        let mut s = state.clone();
        if let Some(start) = s.under_way.as_mut().and_then(|u| u.from.as_mut()) {
            **start = self.clone().add_to(start);
        }
        self.place(&mut s);
        s
    }

    /// Applies `printings_from` to every card placed.
    fn choose_printings(&mut self) {
        let Some(set) = self.printings_from.take() else {
            return;
        };
        let choose = |card: &mut CardDefinition| {
            if card.printing.is_none()
                && let Some(id) = &card.oracle_id
            {
                card.printing = registry::printing_in(id, &set);
            }
        };
        self.permanents.iter_mut().for_each(|(_, c, _)| choose(c));
        for zone in [
            &mut self.hands,
            &mut self.libraries,
            &mut self.sideboards,
            &mut self.command,
        ] {
            zone.iter_mut().for_each(|(_, c)| choose(c));
        }
        for zone in [&mut self.graveyards, &mut self.exiled] {
            zone.iter_mut().for_each(|(_, c, _)| choose(c));
        }
    }

    fn place(self, s: &mut GameState) {
        self.place_cards(s);
        // Rule 613.1b: "you control enchanted permanent" of what's attached.
        crate::engine::control::set_up(s);
        // The game's card table: the cards placed and what they can bring
        // in (`crate::card_table`), from the registry.
        s.complete_card_table(&crate::card_table::Registry);
    }

    fn place_cards(mut self, s: &mut GameState) {
        self.choose_printings();
        // Everything a scenario places has been where it is since before
        // this turn ("put into a graveyard this turn" doesn't see it),
        // unless it was placed with a `*_this_turn` method.
        let before_this_turn = s.turn.number.saturating_sub(1);
        let this_turn = s.turn.number;
        let first_new = s.next_object_id;
        for (player, mana, amount) in self.mana {
            s.player_mut(player).mana_pool.add(mana, amount);
        }
        for (player, card, tapped) in self.permanents {
            // Rule 713.1a: a meld pair's combined back face is a melded
            // permanent, represented by its two cards.
            // Its cards show the printings of the set it does.
            let set = card.printing.as_ref().map(|p| p.set.clone());
            let melded = match card.is_meld_back_face() {
                true => crate::mechanics::meld::melded_permanent(&card)
                    .map(|(_, cards)| cards)
                    .unwrap_or_else(|| {
                        panic!("{} is melded from a card that isn't implemented", card.name)
                    }),
                false => vec![],
            };
            let melded = melded
                .into_iter()
                .map(|mut c| {
                    if let (Some(set), Some(id)) = (&set, &c.oracle_id) {
                        c.printing = registry::printing_in(id, set);
                    }
                    std::sync::Arc::new(c)
                })
                .collect();
            let id = s.new_object(card, player, Zone::Battlefield);
            let obj = s.object_mut(id).unwrap();
            obj.melded = melded;
            obj.summoning_sick = false;
            obj.tapped = tapped;
            // Rule 306.5b: a planeswalker has its printed loyalty in counters.
            if let Some(loyalty) = obj.card.loyalty {
                obj.counters.insert(CounterKind::Loyalty, loyalty);
            }
            // Rule 715.3a: a Saga has the lore counter it enters with.
            for (kind, n) in crate::mechanics::intrinsic_entering_counters(obj, &obj.card) {
                obj.counters.insert(kind, n);
            }
            s.battlefield.push(id);
            // Rules 310.9a / 310.12a: a battle has its protector (a Siege's
            // the first of its controller's opponents).
            let protector = crate::mechanics::battle::is_battle(&s.objects[&id].card)
                .then(|| {
                    crate::mechanics::battle::protector_candidates(s, &s.objects[&id].card, player)
                })
                .and_then(|c| c.first().copied());
            if protector.is_some() {
                s.object_mut(id).unwrap().protector = protector;
            }
            // Rules 614.12a / 607.2d: "as this enters, choose a player / an
            // opponent": the first of its controller's opponents, as a
            // battle's protector is (`chosen_player` chooses another).
            use crate::ability::{Ability, EnterChoiceKind as K, StaticAbility};
            let choice = s.objects[&id].card.abilities.iter().find_map(|a| match a {
                Ability::Static(StaticAbility::AsEntersChoose { kind, .. })
                    if matches!(kind, K::Player | K::Opponent | K::SecretOpponent) =>
                {
                    Some(*kind)
                }
                _ => None,
            });
            if let Some(kind) = choice {
                let chosen = s.opponents(player).first().copied();
                let o = s.object_mut(id).unwrap();
                o.chosen_player = chosen;
                o.player_chosen_secretly_by = (kind == K::SecretOpponent).then_some(player);
            }
        }
        for (player, card) in self.hands {
            let id = s.new_object(card, player, Zone::Hand(player));
            s.player_mut(player).hand.push(id);
        }
        for (player, card) in self.libraries {
            let id = s.new_object(card, player, Zone::Library(player));
            s.player_mut(player).library.push(id);
        }
        let mut placed_this_turn = vec![];
        for (player, card, now) in self.graveyards {
            let id = s.new_object(card, player, Zone::Graveyard(player));
            s.player_mut(player).graveyard.push(id);
            if now {
                placed_this_turn.push(id);
                // Rule 700.1: put there this turn, as the turn's history
                // records it ("cards put into a graveyard from anywhere this
                // turn"): from its owner's library, as a card milled (not a
                // creature that died, nor a discarded card).
                s.history.this_turn.push(GameEvent::ZoneChange {
                    object: id,
                    from: Zone::Library(player),
                    to: Zone::Graveyard(player),
                    player,
                    last_known: None,
                    cause: None,
                    crafting: None,
                    melded_card: false,
                    resolved: false,
                    sacrificed: false,
                    surveilled: false,
                });
                // Rule 700.11: a permanent card put there this turn is a
                // descent.
                if s.object(id)
                    .is_some_and(|o| !o.card.is_token && o.card.is_permanent_card())
                {
                    s.history
                        .this_turn
                        .push(GameEvent::Descended { player, card: id });
                }
            }
        }
        for (player, card) in self.sideboards {
            s.player_mut(player).sideboard.push(card);
        }
        for (player, card) in self.companions {
            s.player_mut(player).companion = card.oracle_id.clone();
            s.player_mut(player).sideboard.push(card);
        }
        for (player, card) in self.command {
            let id = s.new_object(card, player, Zone::Command);
            s.command.push(id);
        }
        for (player, card, now) in self.exiled {
            let id = s.new_object(card, player, Zone::Exile);
            s.exile.push(id);
            if now {
                placed_this_turn.push(id);
            }
        }
        for obj in s.objects.values_mut().filter(|o| o.id.0 >= first_new) {
            obj.zone_entered_turn = if placed_this_turn.contains(&obj.id) {
                this_turn
            } else {
                before_this_turn
            };
        }
        for (player, card, kind, amount) in self.counters {
            let id = s
                .objects
                .values()
                .find(|o| o.owner == player && o.card.oracle_id.as_ref() == Some(&card))
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no {card} owned by {player} for counters"));
            *s.object_mut(id).unwrap().counters.entry(kind).or_insert(0) += amount;
        }
        for (player, card, host_controller, host) in self.attachments {
            let find = |controller: PlayerId, card: &OracleId| {
                s.permanents()
                    .find(|o| o.controller == controller && o.card.oracle_id.as_ref() == Some(card))
                    .map(|o| o.id)
                    .unwrap_or_else(|| panic!("no {card} controlled by {controller}"))
            };
            // The first such Aura or Equipment not attached yet, so the same
            // card can be attached several times.
            let attachment = s
                .permanents()
                .find(|o| {
                    o.controller == player
                        && o.card.oracle_id.as_ref() == Some(&card)
                        && o.attached_to.is_none()
                })
                .map(|o| o.id)
                .unwrap_or_else(|| find(player, &card));
            let host = find(host_controller, &host);
            s.object_mut(attachment).unwrap().attached_to = Some(host);
            // Rule 702.151b: an Equipment with reconfigure attached to a
            // creature isn't one.
            crate::mechanics::reconfigure::became_attached(s, attachment, host);
        }
        for (player, card) in self.on_adventure {
            let id = s
                .exile
                .iter()
                .copied()
                .find(|id| {
                    s.object(*id).is_some_and(|o| {
                        o.owner == player
                            && o.card.oracle_id.as_ref() == Some(&card)
                            && o.on_adventure.is_none()
                    })
                })
                .unwrap_or_else(|| panic!("no {card} of {player} in exile"));
            s.object_mut(id).unwrap().on_adventure = Some(player);
        }
        for (player, card, level) in self.class_levels {
            let id = s
                .permanents()
                .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(&card))
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no {card} controlled by {player} for a level"));
            s.object_mut(id).unwrap().class_level = Some(level);
        }
        for (player, card) in self.solved {
            let id = s
                .permanents()
                .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(&card))
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no {card} controlled by {player} to solve"));
            s.object_mut(id).unwrap().solved = true;
        }
        for (player, card, doors) in self.unlocked {
            let id = s
                .permanents()
                .find(|o| {
                    o.controller == player
                        && o.card.oracle_id.as_ref() == Some(&card)
                        && o.unlocked.is_empty()
                })
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no locked {card} controlled by {player}"));
            assert!(
                s.object(id).is_some_and(|o| o.card.is_room()),
                "{card} isn't a Room"
            );
            let obj = s.object_mut(id).unwrap();
            for door in SplitHalf::BOTH {
                if doors.contains(&door) {
                    obj.unlocked.push(door);
                }
            }
        }
        for (player, card, chosen) in self.chosen_players {
            let id = s
                .permanents()
                .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(&card))
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no {card} controlled by {player} to choose a player"));
            s.object_mut(id).unwrap().chosen_player = Some(chosen);
        }
        for (player, card) in self.prepared {
            let id = s
                .permanents()
                .find(|o| {
                    o.controller == player
                        && o.card.oracle_id.as_ref() == Some(&card)
                        && o.prepared.is_none()
                })
                .map(|o| o.id)
                .unwrap_or_else(|| panic!("no unprepared {card} controlled by {player}"));
            assert!(
                crate::mechanics::prepare::become_prepared(s, id),
                "{card} has no prepare spell"
            );
        }
    }
}
