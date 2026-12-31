//! Test harness shared by the two test suites (the engine suite,
//! `crates/testing/tests/engine/`, and the card suite, `tests/cards/`; each
//! names it `crate::common`). It depends on `mtg_engine_core` alone: the
//! cards it plays are whichever the program's registry has (the card store
//! in the card suite, the fixtures in the engine suite). Every helper goes
//! through the public action interface (`apply`); positions are built with
//! `Scenario`.
//!
//! Two styles: free functions that take a `&GameState` and return the next
//! state (panicking on a rejected action, or returning the `Result` for
//! `try_cast`, `cast_from` and the `activate*` helpers), and `Game`, a
//! mutable wrapper for longer multi-step flows.
//!
//! # Card tests: what trips people up
//!
//! Positions (`Scenario`):
//! - `Scenario::new()` is turn 1, player 0 active in their precombat main
//!   with priority, empty zones. The starting player skips the draw of
//!   their first turn (103.8a): a test that reaches a draw step sets
//!   `.turn(2)`. A player who must draw from an empty library loses (704.5b):
//!   give them `.unknown_library(p, n)`.
//! - Permanents from `.battlefield(..)` aren't summoning sick; anything that
//!   enters during the test (tokens included) is.
//! - Planeswalkers start with their loyalty and Sagas with their first lore
//!   counter (715.3a); `.counters(..)` adds to those.
//! - Scenario permanents skip "enters with" replacements and enter
//!   triggers: put the counters on with `.counters(..)`, or cast the card to
//!   test its entering.
//!
//! Actions:
//! - An activated ability's index (`activate(s, p, source, index, ..)`) counts
//!   every ability the object has now, keywords, statics and triggers
//!   included, not just activated ones: find it with
//!   [`ability_index`] (by a fragment of its text) rather than counting.
//! - A craft ability (702.167) is activated with [`craft`] / [`try_craft`],
//!   naming the materials; its mana comes from the pool (`Scenario::mana`).
//!
//! Decisions (`s.pending`): each `Decision` and `EffectChoice` variant's doc
//! comment says which action answers it (also in `schema/engine.d.ts`).
//! The helpers:
//!
//! | pending | answer with |
//! |---|---|
//! | `TriggerTargets` (603.3d; each trigger's targets are chosen as it's put on the stack, before any resolves) | [`choose_targets`] |
//! | `TriggerMode`, `Optional` ("you may": 1 yes, 0 no), `Number`, `BidLife` (0 lets the high bid stand), `ChoiceOf`, `HybridMana`, `ChoosePlayer`, `TopOrBottom`, `ChoosePile`, `Color`, a colour for `EnterChoice` | [`option`] (an index; each variant's doc says into what) |
//! | `Discard`, `Sacrifice`, `ChooseObjects`, `ChooseCards`, `Behold`, `Blight`, `LegendRule`, `PutOnBottom`, `Untap` | [`choose`] |
//! | `Scry`, `Surveil` | [`choose`] with the cards to move (bottom / graveyard), or [`keep_all`] |
//! | `PayCost` ("unless ... pays", ward, "you may pay") | [`pay`] (`None` declines) |
//! | `MutateOver` (702.140c: 0 over, 1 under; or [`mutate`], which casts it too) | [`option`] |
//! | `EnterChoice` of a creature type or card name | [`name`] |
//! | `CastCopy`, `CastIfAble`, `CastAnyOf` | a `CastSpell` naming the card ([`cast_from`]) |
//! | `ActivateManaAbilities` | [`activate`], once per permanent |
//!
//! More traps:
//! - A built Scenario hasn't checked state-based actions: a 0/0 or an
//!   Equipment that should fall off is still there until something is
//!   applied (`act(&s, GameAction::pass(P0))` once) before asserting.
//! - `Scenario::mana` empties at the next step (mana burns off between
//!   steps); a test that reaches combat pays by tapping lands. Paying from
//!   the pool (`Payment::from_pool()`) may spend a colour on a generic cost
//!   that a later payment needed.
//! - A Scenario that starts in a step doesn't fire that step's "at the
//!   beginning of" triggers or record its start (`StepBegan`): start in the
//!   step before and advance (e.g. the previous end step for an upkeep
//!   trigger; the main phase for "first combat phase" conditions).
//! - `.active_player(P1)` makes it the opponent's turn (`.turn(n)` doesn't);
//!   on their turn they get priority first.
//! - `advance_until` panics in the cleanup step, where nobody has priority:
//!   stop at the end step.
//! - An "up to one" target before a required one is skipped with
//!   `Target::Unchosen`.
//! - A free "you may cast that card" is accepted by casting with
//!   `Payment { alternative: Some(AlternativeCost::WithoutPayingManaCost), .. }`.
//! - A land with a fixed "{T}: Add {X}" has no `mana_choices`: activate it
//!   and read the pool. Mana abilities have no text, so [`ability_index`]
//!   can't find them; match the variant.
//! - Changelings and "all creature types" don't list every type in
//!   `subtypes`: ask `characteristics(..).has_subtype(..)`.
//! - A choice asked mid-resolution comes before state-based actions: a
//!   creature dealt lethal damage by the same spell is still there.
//! - An activated ability's own trigger (or a spell's cast trigger) sits
//!   above it on the stack: resolve twice.
//!
//! The engine doesn't ask when the rules leave no choice: a discard or
//! sacrifice with exactly as many candidates as required happens at once,
//! so assert on `s.pending` before answering rather than assuming a
//! decision comes.
//! - `Objects::This` follows the card through one zone change: in an enters
//!   trigger, "exile it. If you do" must be
//!   `Objects::Matching(ObjectFilter::attached_self())`, or a creature that
//!   died in response is exiled from the graveyard and still pays off.
//! - `Trigger::deals_damage(.., DamageRecipient::Player(..))`: the source is
//!   `Objects::Triggering`, the damaged player `PlayerRef::Triggering`.
//! - A discard with a choice is `Decision::EffectChoice { EffectChoice::Discard }`
//!   (answer with `choose`), not `Decision::Discard`.
//! - `Scenario` runs no state-based actions before the first action: a 1/0
//!   is still on the battlefield until something happens.
//! - `Scenario::attached` with a "you control enchanted creature" Aura gives
//!   its controller the creature: find it among theirs.
//! - `ObjectFilter::color(..)` twice is "red or green" (at least one of);
//!   `.tapped(true)` takes a bool; `Predicate::Not(Box::new(..))` has no
//!   `.not()` helper; `Color` comes from `mtg_engine_core::mana`.
//! - "X plus Y" where one object counts in both (creatures plus
//!   planeswalkers) is `Amount::Minus(a, Amount::Scaled(b, -1))`; an
//!   `any_of` count counts a creature planeswalker once.
//! - Only the active player has priority first: an opponent casting an
//!   instant on your turn is refused (it looks like a target error); use
//!   `.active_player(P1)` or let the active player pass.
//! - "Put all X" through `ChooseCards { min: u32::MAX }` still asks; answer
//!   with every candidate. `search_and_or` asks which zones first (0 the
//!   first, 1 the second, 2 both). A "you may" answers `option` 1 for yes;
//!   `PayOrElse` asks `option` 0 to pay, 1 to decline.
//! - "Tap an untapped [filter] you control" is paid in the action:
//!   `Payment { additional: vec![AdditionalCost::Tap(vec![id])], .. }`. What
//!   a mana ability's own cost names, while paying for something else, goes
//!   with it: `ManaSource::new(altar, 0, choice).paying(vec![..])`.
//! - `.with_type(X)` after `creature()` / `artifact()` widens the type list
//!   ("creature or X"); "X creature" is `.with(Predicate::Type(vec![X]))`.
//!   `ChooseCards { min: u32::MAX }` over every candidate moves them without
//!   asking; the rest's order is the next decision. Exile is the global
//!   `GameState::exile` (filter by `owner`).
//! - An optional resolution sacrifice (`PayOrElse` + `ResolutionCost::Sacrifice`)
//!   asks `EffectChoice::Sacrifice { optional: true }`: answer `choose` with
//!   the permanent, or an empty list to decline (not `option`).
//! - A runtime card can't be put into a library by `Scenario`: put it in the
//!   graveyard and move it with a runtime `{0}` instant (`PutIntoLibrary`).
//! - `attack(..)` needs the Scenario to start at `.step(Step::DeclareAttackers)`.
//!   Enlist (702.154) is chosen in the declaration: [`attack_enlisting`];
//!   its +X/+0 trigger goes on the stack above the attack triggers. So are
//!   bands (702.22c): [`attack_banding`].
//! - A test crossing into the opponent's turn needs `.unknown_library(P1, n)`,
//!   or P1 loses drawing from an empty library and `advance_until` panics
//!   with "nobody has priority".
//! - An activated ability's index counts the static and triggered abilities
//!   before it ("{T}: Add" on a tapland is index 1).
//! - A back face with no mana cost needs `.with_color_indicator(..)`;
//!   `Scenario::battlefield_transformed` puts a DFC back face up.
//! - Object ids from one `Scenario` mean nothing in another; find objects
//!   again after each `.build()`.
//! - "[Permanents] can't block this turn" is `Effect::restrict(..)`, "if it
//!   would die, exile it instead" `Effect::exile_instead_of_dying(..)`, any
//!   other rule about objects `Effect::rule_about(..)`. Given `Matching(..)`
//!   they cover later arrivals (611.2c); for "those creatures" name the set
//!   first (`Effect::Call`). What changes characteristics (`Pump`,
//!   `gain_keyword`) always fixes its set.
//! - `StackEntry` has no `id`; a spell's object is `stack[i].source_object()`.
//!   The library's top is `first()`, its bottom `last()`.
//! - `.that_dealt_damage_this_turn()` is "dealt damage" (a source); "was dealt
//!   damage this turn" is `.events_this_turn(EventFilter::new(EventKind::DamageDealt),
//!   EventRole::Object)`. `GameState::power` / `toughness` are `Option<i32>`.
//! - Divided damage lists one target entry per point (`[Player(P1); 3]`).
//! - `ObjectFilter::any_of(..)` keeps the base filter's predicates: "a red
//!   creature or spell" starts from `in_zone(FilterZone::Any)`.
//! - "Prevent all damage that would be dealt to it this turn" is
//!   `DamageShield::to(DamageTo::Target(i)).effect()`.
//! - A card needing "a [subtype] planeswalker" that isn't in the store:
//!   test with a runtime `CardDefinition::planeswalker(OracleId::new("test-x"), ..)`
//!   placed with `Scenario::permanent`.
//! - `cast` leaves a creature spell on the stack: its enters trigger's
//!   `TriggerTargets` / `TriggerMode` appears only after `resolve_top`, and
//!   resolving the trigger takes another. Check `s.pending` before answering:
//!   a choice the engine sees no real choice in isn't asked.
//! - `Decision::TriggerMode` lists the still-choosable modes in `available`;
//!   `choose_none` stops a "one or more" choice. A choose-two trigger takes one
//!   `option` per mode, then one `choose_targets` with every mode's targets in
//!   mode order. A modal spell cast with `cast_from` needs `.mode(Some(i))`.
//! - `EffectChoice::CastIfAble` (discover, cascade) is `option(0)` to decline
//!   or `cast_from(.., free())` to cast; there is no option 1.
//! - `Scenario` puts a Saga on the battlefield at lore 1 without triggering
//!   chapter I: the next precombat main triggers chapter II. Cast it to test
//!   chapter I (the first `resolve_top` leaves chapter I's targets pending).
//! - `advance_until(.. stack.len() == 1)` panics if a trigger raises
//!   `TriggerTargets` on the way: wait for that decision instead.
//! - Asserting "can't block": advance to the declare-blockers decision first,
//!   or every block attempt fails for the wrong reason. The step is
//!   `Step::EndOfCombat`; the turn is `s.turn.number` / `s.turn.step`.
//! - Pool mana from `Scenario::mana` empties at the next step: a payment made
//!   at beginning of combat needs a land (`Payment::tap(&[land])`).
//! - Cards from `.unknown_library(..)` have no card types: a test counting
//!   shared types needs known cards.
//! - A milled or otherwise moved card is a new object (400.7): look it up
//!   again (`find_in_graveyard`) rather than reusing its library id.
//! - Card file names spell punctuation out: "U.S.S. Enterprise" is
//!   `u_s_s_enterprise..`, apostrophes are dropped ("M'Benga" is `mbenga`).

// The harness's paths name the engine as the tests do.
extern crate mtg_engine_core as mtg_engine;

pub mod queries_common;

use mtg_engine::stack::StackSource;

use mtg_engine::*;

pub const P0: PlayerId = PlayerId(0);

pub const P1: PlayerId = PlayerId(1);

/// The cards the harness itself uses, by oracle id: whichever registry the
/// program has (the store, or the engine suite's fixtures) supplies them.
const FOREST: OracleId = OracleId::from_static("b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6");
const HARMLESS_OFFERING: OracleId = OracleId::from_static("f5d32e5f-066b-42cf-8dd1-072a96275313");
const HANWEIR_BATTLEMENTS: OracleId = OracleId::from_static("0e735ba6-7fd1-4d12-b20c-21525dc1e2b5");
const HANWEIR_GARRISON: OracleId = OracleId::from_static("7cb29569-48e1-4782-9906-fad155ebfafe");
const HANWEIR_THE_WRITHING_TOWNSHIP: OracleId =
    OracleId::from_static("f4905c40-003e-4992-b8d7-3f07ba09c686");

pub struct Game {
    pub s: GameState,
}

impl Game {
    /// Two-player game, decks unshuffled (index 0 = top), no mulligans,
    /// player 0 starts.
    pub fn new(deck0: &[OracleId], deck1: &[OracleId]) -> Game {
        let mut config = GameConfig::two_player(
            registry::deck(deck0).unwrap(),
            registry::deck(deck1).unwrap(),
        );
        config.shuffle = false;
        config.mulligans = false;
        config.starting_player = Some(P0);
        Game {
            s: GameState::new(config).unwrap(),
        }
    }

    /// A game where each player's deck is `n` Forests.
    pub fn forests(n: usize) -> Game {
        let deck: Vec<OracleId> = vec![FOREST; n];
        Game::new(&deck, &deck)
    }

    /// Continues from a position built with `Scenario`.
    pub fn from(scenario: Scenario) -> Game {
        Game {
            s: scenario.build(),
        }
    }

    pub fn act(&mut self, action: GameAction) {
        match apply(&self.s, action.clone(), &ApplyFlags::NONE) {
            Ok(next) => self.s = next,
            Err(e) => {
                let last: Vec<String> = self.s.log.iter().map(|l| l.render()).collect();
                panic!("action {action:?} rejected: {e}\nthe last action's log:\n{last:#?}");
            }
        }
    }

    /// Asserts an action is rejected and returns the error.
    pub fn rejected(&self, action: GameAction) -> InvalidAction {
        match apply(&self.s, action.clone(), &ApplyFlags::NONE) {
            Ok(_) => panic!("action {action:?} should have been rejected"),
            Err(e) => e,
        }
    }

    pub fn pass(&mut self) {
        let p = self.s.priority.expect("nobody has priority");
        self.act(GameAction::pass(p));
    }

    /// Takes the default action for whatever the engine is waiting on: pass
    /// priority, or decline any pending decision.
    pub fn step_forward(&mut self) {
        match self.s.pending.clone() {
            None => self.pass(),
            Some(Decision::DeclareAttackers { player }) => {
                self.act(GameAction::declare_attackers(player, vec![]).build())
            }
            Some(Decision::DeclareBlockers { player, .. }) => {
                self.act(GameAction::declare_blockers(player, vec![]).build())
            }
            Some(d @ Decision::AssignCombatDamage { player, .. }) => {
                self.act(GameAction::AssignCombatDamage {
                    player,
                    assignment: default_damage_assignment(&d),
                })
            }
            Some(Decision::Discard { player, count }) => {
                let objects = self.s.player(player).hand[..count].to_vec();
                self.act(GameAction::ChooseObjects { player, objects })
            }
            Some(other) => panic!("no default for decision {other:?}"),
        }
    }

    /// Every player passes once, so the top of the stack resolves (rule
    /// 117.4). Anything that triggers on resolution is left on the stack.
    pub fn resolve_top(&mut self) {
        assert!(!self.s.stack.is_empty(), "stack is empty");
        let n = self.s.players_in_game().count();
        for _ in 0..n {
            self.pass();
        }
    }

    /// Drives the game to the given turn and step (declining all decisions).
    pub fn advance_to(&mut self, turn: u32, step: Step) {
        while !(self.s.turn.number == turn && self.s.turn.step == step) {
            assert!(
                self.s.turn.number <= turn,
                "overshot turn {turn}, now at turn {}",
                self.s.turn.number
            );
            assert!(!self.s.is_finished(), "game ended while advancing");
            self.step_forward();
        }
    }

    pub fn hand(&self, p: PlayerId, card: &OracleId) -> ObjectId {
        self.s
            .find_in_hand(p, card)
            .unwrap_or_else(|| panic!("{card} not in {p}'s hand"))
    }

    pub fn bf(&self, p: PlayerId, card: &OracleId) -> ObjectId {
        self.s
            .find_on_battlefield(p, card)
            .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
    }

    pub fn play_land(&mut self, p: PlayerId, card: &OracleId) {
        let card = self.hand(p, card);
        self.act(GameAction::play_land(p, card).build());
    }

    /// Taps an untapped permanent with the given oracle id for mana (ability 0).
    pub fn tap_for_mana(&mut self, p: PlayerId, card: &OracleId) {
        let source = self
            .s
            .permanents()
            .find(|o| o.controller == p && o.card.oracle_id.as_ref() == Some(card) && !o.tapped)
            .map(|o| o.id)
            .unwrap_or_else(|| panic!("no untapped {card}"));
        self.act(GameAction::activate(p, source, 0).build());
    }

    pub fn cast(&mut self, p: PlayerId, card: &OracleId, targets: Vec<Target>) {
        let card = self.hand(p, card);
        self.act(GameAction::cast(p, card).targets(targets).build());
    }

    pub fn life(&self, p: PlayerId) -> i32 {
        self.s.player(p).life
    }

    pub fn attack(&mut self, p: PlayerId, attackers: &[ObjectId], target: PlayerId) {
        let attackers = attackers
            .iter()
            .map(|a| AttackDeclaration {
                attacker: *a,
                target: AttackTarget::Player(target),
            })
            .collect();
        self.act(GameAction::declare_attackers(p, attackers).build());
    }

    pub fn block(&mut self, p: PlayerId, blocks: &[(ObjectId, ObjectId)]) {
        let blockers = blocks
            .iter()
            .map(|(b, a)| BlockDeclaration {
                blocker: *b,
                attacker: *a,
            })
            .collect();
        self.act(GameAction::declare_blockers(p, blockers).build());
    }
}

// ----- Free functions over `&GameState` -------------------------------------

/// Whether the last action's log names `card` to `viewer`
/// (`GameState::view_for`).
pub fn log_names(s: &GameState, viewer: PlayerId, card: &str) -> bool {
    let log = mtg_engine::queries::log_text(&s.view_for(viewer));
    log.iter().any(|line| line.contains(card))
}

/// Applies `action`, panicking if it's refused.
pub fn act(s: &GameState, action: GameAction) -> GameState {
    apply(s, action, &ApplyFlags::NONE).unwrap_or_else(|e| panic!("{e}"))
}

/// Casts `card` (any zone) with no X and no mode.
pub fn cast_from(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(payment)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Casts the card with this oracle id from `player`'s hand.
pub fn try_cast(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let card = s
        .find_in_hand(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s hand"));
    cast_from(s, player, card, targets, payment)
}

pub fn cast(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    payment: Payment,
) -> GameState {
    try_cast(s, player, card, targets, payment).unwrap_or_else(|e| panic!("{e}"))
}

/// Resolves the stack until it's empty, a decision is pending or the game is
/// over (someone drew from an empty library: a test that draws needs one).
pub fn resolve_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..1000 {
        if s.stack.is_empty() || s.pending.is_some() || s.is_finished() {
            return s;
        }
        s = resolve_top(&s);
    }
    panic!("the stack still isn't empty after resolving 1000 times");
}

/// Rule 702.103a: `player` casts `card` from hand bestowed (for its bestow
/// cost, paid from the pool) onto the creature `target`, and it resolves.
pub fn cast_bestowed(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    target: ObjectId,
) -> GameState {
    let paid = Payment {
        alternative: Some(AlternativeCost::Bestow),
        ..Payment::from_pool()
    };
    resolve_top(&cast(s, player, card, vec![Target::Object(target)], paid))
}

/// Casts the player's `card` from their hand for its mutate cost (rule
/// 702.140a) targeting `onto`, paid from the pool.
pub fn cast_mutating(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    onto: ObjectId,
) -> GameState {
    let id = s.find_in_hand(player, card).expect("card in hand");
    let payment = Payment {
        alternative: Some(AlternativeCost::Mutate),
        ..Payment::from_pool()
    };
    cast_from(s, player, id, vec![Target::Object(onto)], payment).unwrap()
}

/// [`cast_mutating`], resolved: it merges with `onto`, over it or under it
/// (702.140c), and its "mutates" triggers wait for their targets or on the
/// stack.
pub fn mutate(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    onto: ObjectId,
    over: bool,
) -> GameState {
    let s = resolve_top(&cast_mutating(s, player, card, onto));
    option(&s, player, usize::from(!over))
}

/// P0's `card` with mutate merged with their `bear`, over it or under it, in
/// a position with mana to spare: the state then, and the creature.
pub fn mutate_onto_bear(
    scenario: Scenario,
    card: &OracleId,
    bear: &OracleId,
    over: bool,
) -> (GameState, ObjectId) {
    let s = plenty(
        scenario
            .battlefield(P0, std::slice::from_ref(bear))
            .hand(P0, std::slice::from_ref(card)),
        P0,
    )
    .build();
    let onto = s.find_on_battlefield(P0, bear).expect("bear");
    (mutate(&s, P0, card, onto, over), onto)
}

/// The position with P0's Hanweir Battlements and Hanweir Garrison melded
/// (rule 701.42) into Hanweir, the Writhing Township (7/4), and more mana
/// than P0 needs: the state, and the melded permanent.
pub fn with_hanweir_melded(scenario: Scenario) -> (GameState, ObjectId) {
    let s = plenty(
        scenario.battlefield(P0, &[HANWEIR_BATTLEMENTS, HANWEIR_GARRISON]),
        P0,
    )
    .build();
    let s = resolve_top(
        &use_ability(&s, P0, &HANWEIR_BATTLEMENTS, "meld them", vec![]).expect("they meld"),
    );
    let melded = bf(&s, P0, &HANWEIR_THE_WRITHING_TOWNSHIP);
    (s, melded)
}

/// More mana of every kind in `player`'s pool than a card costs, for a test
/// that isn't about paying.
pub fn plenty(scenario: Scenario, player: PlayerId) -> Scenario {
    use ManaType::*;
    [White, Blue, Black, Red, Green, Colorless]
        .into_iter()
        .fold(scenario, |s, m| s.mana(player, m, 9))
}

/// Advances to the next upkeep with something on the stack or to decide
/// (an "at the beginning of upkeep" trigger).
pub fn to_upkeep_trigger(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::Upkeep && (s.pending.is_some() || !s.stack.is_empty())
    })
}

/// Mana of `cost` (`"{3}{G}{G}"`) as a pool: colours exactly, generic as
/// colorless.
pub fn pool_for(scenario: Scenario, player: PlayerId, cost: &str) -> Scenario {
    let mut scenario = scenario;
    let mut generic = 0;
    for sym in cost.split('}').filter(|c| !c.is_empty()) {
        let sym = sym.trim_start_matches('{');
        let color = match sym {
            "W" => Some(ManaType::White),
            "U" => Some(ManaType::Blue),
            "B" => Some(ManaType::Black),
            "R" => Some(ManaType::Red),
            "G" => Some(ManaType::Green),
            n => {
                generic += n.parse::<u32>().expect("generic cost");
                None
            }
        };
        if let Some(c) = color {
            scenario = scenario.mana(player, c, 1);
        }
    }
    if generic > 0 {
        scenario = scenario.mana(player, ManaType::Colorless, generic);
    }
    scenario
}

/// A bestow card in P0's hand cast bestowed (paying `bestow_cost`) onto
/// P0's Bear Cub (a 2/2): the state after it resolves, the creature, and
/// the bestowed Aura.
pub fn bestow_on_bear(
    card: &OracleId,
    bestow_cost: &str,
    bear_cub: &OracleId,
) -> (GameState, ObjectId, ObjectId) {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, std::slice::from_ref(bear_cub))
            .hand(P0, std::slice::from_ref(card)),
        P0,
        bestow_cost,
    )
    .build();
    let bear = s.find_on_battlefield(P0, bear_cub).expect("bear");
    let s = cast_bestowed(&s, P0, card, bear);
    let aura = s.find_on_battlefield(P0, card).expect("bestowed aura");
    (s, bear, aura)
}

/// A card cast normally from P0's hand (paying `cost`) and resolved: the
/// state and the permanent.
pub fn cast_creature(card: &OracleId, cost: &str) -> (GameState, ObjectId) {
    let s = pool_for(
        Scenario::new().hand(P0, std::slice::from_ref(card)),
        P0,
        cost,
    )
    .build();
    let s = resolve_stack(&cast(&s, P0, card, vec![], Payment::from_pool()));
    let id = s.find_on_battlefield(P0, card).expect("on battlefield");
    (s, id)
}

/// Casts from hand with a value for X.
pub fn cast_x(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    x: u32,
    payment: Payment,
) -> GameState {
    let card = s.find_in_hand(player, card).unwrap();
    act(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .x(x)
            .payment(payment)
            .build(),
    )
}

/// Casts a modal spell from hand with the chosen mode.
pub fn cast_mode(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    payment: Payment,
    mode: Option<usize>,
) -> GameState {
    let card = s.find_in_hand(player, card).unwrap();
    act(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(payment)
            .mode(mode)
            .build(),
    )
}

/// Casts Harmless Offering ("Target opponent gains control of target
/// permanent you control", `{2}{R}`, which must be in `player`'s hand and
/// pool) and resolves the stack: `object` changes control to `player`'s
/// opponent. For testing what a card makes of a permanent's controller after
/// it entered.
pub fn give_away(s: &GameState, player: PlayerId, object: ObjectId) -> GameState {
    let to = if player == P0 { P1 } else { P0 };
    let mut s = cast(
        s,
        player,
        &HARMLESS_OFFERING,
        vec![Target::Player(to), Target::Object(object)],
        Payment::from_pool(),
    );
    // Anything it triggers (prowess, say) resolves first.
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.object(object).map(|o| o.controller), Some(to));
    s
}

/// Every player passes once, so the top of the stack resolves (rule 117.4).
pub fn resolve_top(s: &GameState) -> GameState {
    let mut s = s.clone();
    for _ in 0..s.players_in_game().count() {
        s = act(
            &s,
            GameAction::pass(s.priority.expect("nobody has priority")),
        );
    }
    s
}

pub fn activate(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    activate_x(s, player, source, ability, targets, payment, 0)
}

/// `player` activates the ability `fragment` names (an eternalize or
/// embalm ability, 702.129a / 702.128a) of the card with this oracle id in
/// their graveyard, paying `payment`, and the ability resolves.
pub fn activate_from_graveyard(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    fragment: &str,
    payment: Payment,
) -> GameState {
    let id = s
        .find_in_graveyard(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s graveyard"));
    let i = ability_index(s, id, fragment);
    resolve_top(&activate(s, player, id, i, vec![], payment).unwrap_or_else(|e| panic!("{e}")))
}

/// Activates `source`'s craft ability (rule 702.167a), exiling `materials`
/// (each an `AdditionalCost::Exile`) and paying the mana from the pool,
/// without resolving it.
pub fn try_craft(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    materials: &[ObjectId],
) -> Result<GameState, InvalidAction> {
    let index = s
        .abilities_of(source)
        .iter()
        .position(|a| matches!(a, Ability::Craft(_)))
        .expect("a craft ability");
    let payment = Payment {
        additional: materials
            .iter()
            .map(|id| AdditionalCost::Exile(*id))
            .collect(),
        ..Payment::from_pool()
    };
    activate(s, player, source, index, vec![], payment)
}

/// Crafts (see [`try_craft`]) and resolves the craft ability: the card
/// returns transformed.
pub fn craft(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    materials: &[ObjectId],
) -> GameState {
    resolve_top(&try_craft(s, player, source, materials).unwrap_or_else(|e| panic!("{e}")))
}

/// Activates an ability with a value for X in its cost.
pub fn activate_x(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    targets: Vec<Target>,
    payment: Payment,
    x: u32,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::activate(player, source, ability)
            .targets(targets)
            .payment(payment)
            .x(x)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Activates a mana ability that asks which type of mana to add.
pub fn activate_for_mana(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    payment: Payment,
    mana: ManaType,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::activate(player, source, ability)
            .payment(payment)
            .mana_choice(mana)
            .build(),
        &ApplyFlags::NONE,
    )
}

pub fn play_land(s: &GameState, player: PlayerId, land: &OracleId) -> GameState {
    let card = s.find_in_hand(player, land).unwrap();
    act(s, GameAction::play_land(player, card).build())
}

/// Answers a decision that asks for objects.
pub fn choose(s: &GameState, player: PlayerId, objects: Vec<ObjectId>) -> GameState {
    act(s, GameAction::ChooseObjects { player, objects })
}

/// The cards the resolving effect lets a player cast now ("you may cast a
/// spell from your graveyard", rule 608.2g): each may be cast at once, and
/// option 0 casts none.
pub fn castable_now(s: &GameState) -> Vec<ObjectId> {
    match mtg_engine_core::queries::pending_cast(s) {
        Some(offer) => offer.castable,
        None => panic!("expected spells to cast, got {:?}", s.pending),
    }
}

/// Answers a pending surveil or scry with no cards moved: all stay on top.
pub fn keep_all(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Surveil { .. } | EffectChoice::Scry { .. },
            ..
        }) => choose(s, *player, vec![]),
        other => panic!("expected a surveil or scry, got {other:?}"),
    }
}

/// Answers a decision that asks for one of several options.
pub fn option(s: &GameState, player: PlayerId, option: usize) -> GameState {
    act(s, GameAction::ChooseOption { player, option })
}

/// Answers "target ... of an opponent's choice" with `target`, one of the
/// offered objects.
pub fn opponent_targets(s: &GameState, player: PlayerId, target: ObjectId) -> GameState {
    let Some(Decision::ChooseTargetOfOpponentsChoice { candidates, .. }) = &s.pending else {
        panic!(
            "expected a target of an opponent's choice, got {:?}",
            s.pending
        );
    };
    let at = candidates.iter().position(|t| *t == Target::Object(target));
    option(s, player, at.expect("one of the candidates"))
}

/// The cards in exile `owner` owns, in exile's order.
pub fn exiled_owned_by(s: &GameState, owner: PlayerId) -> Vec<ObjectId> {
    s.exile
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(|o| o.owner == owner))
        .collect()
}

/// Answers "you may put [N cards] ... If you do" with yes, then names
/// `picks` when the cards are asked for (with exactly N candidates they
/// aren't).
pub fn accept_and_choose(s: &GameState, player: PlayerId, picks: Vec<ObjectId>) -> GameState {
    let s = option(s, player, 1);
    if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseObjects { .. },
            ..
        })
    ) {
        choose(&s, player, picks)
    } else {
        s
    }
}

/// Answers a decision that asks for a name (a card name or a type).
///
/// The named card may be any card in existence: like a client, this adds
/// its definition (which the choice is judged by) from the registry when
/// the game doesn't have it, and tries again (`card_table::apply_with_cards`).
pub fn name(s: &GameState, player: PlayerId, name: &str) -> GameState {
    card_table::apply_with_cards(
        s,
        GameAction::ChooseName {
            player,
            name: name.to_string(),
        },
        &ApplyFlags::NONE,
        &card_table::Registry,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

/// Answers a decision that asks for targets (a trigger's, or new targets).
pub fn choose_targets(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    act(s, GameAction::ChooseTargets { player, targets })
}

/// `player` chooses `target` for a spell or ability whose target is "of an
/// opponent's choice" (`Decision::ChooseTargetOfOpponentsChoice`).
pub fn choose_offered(s: &GameState, player: PlayerId, target: Target) -> GameState {
    let Some(Decision::ChooseTargetOfOpponentsChoice { candidates, .. }) = &s.pending else {
        panic!(
            "expected a target of an opponent's choice, got {:?}",
            s.pending
        );
    };
    let pick = candidates.iter().position(|t| *t == target);
    option(s, player, pick.expect("not a candidate"))
}

/// Answers a "pay this cost?" decision; `None` declines.
pub fn pay(s: &GameState, player: PlayerId, payment: Option<Payment>) -> GameState {
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::PayCost { .. },
                ..
            })
        ),
        "expected a pay-cost decision, got {:?}",
        s.pending
    );
    act(s, GameAction::PayCost { player, payment })
}

/// Declares `attackers`, all attacking `defender`.
pub fn attack(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    defender: PlayerId,
) -> GameState {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    act(s, GameAction::declare_attackers(player, attackers).build())
}

/// Declares `attackers`, all attacking `defender`; the result, for refusals.
pub fn try_declare_attack(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    apply(
        s,
        GameAction::declare_attackers(player, attackers).build(),
        &ApplyFlags::NONE,
    )
}

/// Declares `(blocker, attacker)` pairs as `player`'s blocks; the result,
/// for refusals.
pub fn try_declare_blocks(
    s: &GameState,
    player: PlayerId,
    pairs: &[(ObjectId, ObjectId)],
) -> Result<GameState, InvalidAction> {
    let blocks = pairs
        .iter()
        .map(|(blocker, attacker)| BlockDeclaration {
            blocker: *blocker,
            attacker: *attacker,
        })
        .collect();
    apply(
        s,
        GameAction::declare_blockers(player, blocks).build(),
        &ApplyFlags::NONE,
    )
}

/// Runs the game from P0's precombat main to P0's declare-attackers decision.
pub fn to_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Runs the game until `player` must declare blockers.
pub fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// Declares `attackers`, all attacking `defender`, each `(attacker,
/// creature)` pair enlisting (rule 702.154a); the result, for refusals.
pub fn try_attack_enlisting(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    enlist: &[(ObjectId, ObjectId)],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    let mut action = GameAction::declare_attackers(player, attackers);
    for (attacker, creature) in enlist {
        action = action.enlist(*attacker, *creature);
    }
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// [`try_attack_enlisting`], panicking on a refusal.
pub fn attack_enlisting(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    enlist: &[(ObjectId, ObjectId)],
    defender: PlayerId,
) -> GameState {
    try_attack_enlisting(s, player, attackers, enlist, defender).unwrap_or_else(|e| panic!("{e}"))
}

/// Passes priority until `Decision::DeclareAttackers`.
pub fn at_declare_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Declares `attackers`, all attacking `defender`, exerting those in
/// `exert` as they attack (rule 701.43d); the result, for refusals.
pub fn try_attack_exerting(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    exert: &[ObjectId],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    let mut action = GameAction::declare_attackers(player, attackers);
    for attacker in exert {
        action = action.exert(*attacker);
    }
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// [`try_attack_exerting`], panicking on a refusal.
pub fn attack_exerting(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    exert: &[ObjectId],
    defender: PlayerId,
) -> GameState {
    try_attack_exerting(s, player, attackers, exert, defender).unwrap_or_else(|e| panic!("{e}"))
}

/// Declares `attackers`, all attacking `defender`, in these `bands` (rules
/// 508.1e, 702.22c); the result, for refusals.
pub fn try_attack_banding(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    bands: &[&[ObjectId]],
    defender: PlayerId,
) -> Result<GameState, InvalidAction> {
    let attackers = attackers
        .iter()
        .map(|a| AttackDeclaration {
            attacker: *a,
            target: AttackTarget::Player(defender),
        })
        .collect();
    let mut action = GameAction::declare_attackers(player, attackers);
    for band in bands {
        action = action.band(band);
    }
    apply(s, action.build(), &ApplyFlags::NONE)
}

/// [`try_attack_banding`], panicking on a refusal.
pub fn attack_banding(
    s: &GameState,
    player: PlayerId,
    attackers: &[ObjectId],
    bands: &[&[ObjectId]],
    defender: PlayerId,
) -> GameState {
    try_attack_banding(s, player, attackers, bands, defender).unwrap_or_else(|e| panic!("{e}"))
}

/// Declares a single block.
pub fn block(s: &GameState, player: PlayerId, blocker: ObjectId, attacker: ObjectId) -> GameState {
    act(
        s,
        GameAction::declare_blockers(player, vec![BlockDeclaration { blocker, attacker }]).build(),
    )
}

/// Passes priority (declining attacks and blocks) until `done`.
pub fn advance_until(s: &GameState, done: impl Fn(&GameState) -> bool) -> GameState {
    advance_until_logging(s, &mut vec![], done)
}

/// `advance_until`, appending each `apply` call's log entries to `log`, as
/// a client keeps the game's history (`GameState::log` holds only the last
/// call's).
pub fn advance_until_logging(
    s: &GameState,
    log: &mut Vec<mtg_engine::i18n::Message>,
    done: impl Fn(&GameState) -> bool,
) -> GameState {
    let mut s = s.clone();
    for _ in 0..300 {
        if done(&s) {
            return s;
        }
        let action = match s.pending.clone() {
            None => GameAction::pass(s.priority.expect("nobody has priority")),
            Some(Decision::DeclareAttackers { player }) => {
                GameAction::declare_attackers(player, vec![]).build()
            }
            Some(Decision::DeclareBlockers { player, .. }) => {
                GameAction::declare_blockers(player, vec![]).build()
            }
            Some(d @ Decision::AssignCombatDamage { player, .. }) => {
                GameAction::AssignCombatDamage {
                    player,
                    assignment: default_damage_assignment(&d),
                }
            }
            Some(other) => panic!("unexpected decision {other:?}"),
        };
        s = act(&s, action);
        log.extend(s.log.iter().cloned());
    }
    panic!("never reached the condition");
}

/// A legal answer to `Decision::AssignCombatDamage`: lethal damage to each
/// blocker in turn, the rest to what a trampler attacks (or the last blocker),
/// and past a planeswalker's loyalty to its controller where it may.
pub fn default_damage_assignment(d: &Decision) -> Vec<DamageAssignment> {
    let Decision::AssignCombatDamage {
        amount,
        blockers,
        trample_to,
        over_planeswalker,
        ..
    } = d
    else {
        panic!("not a damage assignment: {d:?}");
    };
    let mut left = *amount;
    let mut out: Vec<DamageAssignment> = blockers
        .iter()
        .map(|(b, lethal)| {
            let n = left.min(*lethal);
            left -= n;
            DamageAssignment {
                target: Target::Object(*b),
                amount: n,
            }
        })
        .collect();
    match trample_to {
        // Rule 702.19c: past the planeswalker, its controller.
        Some(t) if let Some((first, player)) = over_planeswalker => {
            let n = left.min(*first);
            out.push(DamageAssignment {
                target: *t,
                amount: n,
            });
            out.push(DamageAssignment {
                target: *player,
                amount: left - n,
            });
        }
        Some(t) => out.push(DamageAssignment {
            target: *t,
            amount: left,
        }),
        None => out.last_mut().unwrap().amount += left,
    }
    // The planeswalker it attacks may be blocking it too.
    let mut merged: Vec<DamageAssignment> = vec![];
    for a in out {
        match merged.iter_mut().find(|m| m.target == a.target) {
            Some(m) => m.amount += a.amount,
            None => merged.push(a),
        }
    }
    merged
}

// ----- Payments and lookups -------------------------------------------------

/// Pays with `sources` and kicks once.
pub fn kicked(sources: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Kicker { times: 1 }],
        ..Payment::tap(sources)
    }
}

/// "Without paying its mana cost."
pub fn free() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    }
}

/// The exiled card with this oracle id.
pub fn exiled(s: &GameState, card: &OracleId) -> ObjectId {
    *s.exile
        .iter()
        .find(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in exile"))
}

/// The object of the spell at `index` on the stack (0 = bottom).
pub fn spell_at(s: &GameState, index: usize) -> ObjectId {
    match s.stack[index].source {
        StackSource::Spell(id) => id,
        ref other => panic!("not a spell: {other:?}"),
    }
}

/// The object an "as this enters" choice is being made for, checked to be `card`.
pub fn enter_choice_for(s: &GameState, card: &OracleId) -> ObjectId {
    match &s.pending {
        Some(Decision::EnterChoice { object, .. }) => {
            assert_eq!(
                s.object(*object).unwrap().card.oracle_id.as_ref(),
                Some(card)
            );
            *object
        }
        other => panic!("expected an enter choice, got {other:?}"),
    }
}

/// Index of `Color::Green` in `Color::ALL`, for `ChooseOption` answers.
pub const GREEN: usize = 4;

/// A Jace planeswalker card, for beholding a Jace (rule 701.4a).
pub fn test_jace() -> CardDefinition {
    CardDefinition::planeswalker(OracleId::new("test-jace"), "Test Jace", "{2}{U}", "Jace", 3)
}

// ----- Rooms (rule 709.5) ---------------------------------------------------

/// `player` casts `half` of the Room with this oracle id from their hand
/// (rule 709.3).
pub fn cast_room_half(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    half: SplitHalf,
    targets: Vec<Target>,
    payment: Payment,
) -> GameState {
    let card = s
        .find_in_hand(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s hand"));
    act(
        s,
        GameAction::cast(player, card)
            .half(half)
            .targets(targets)
            .payment(payment)
            .build(),
    )
}

// ----- Split cards and aftermath (rules 709.3, 702.127) ---------------------

/// `player` casts `half` of the split card `card` (wherever it is: a hand,
/// or a graveyard for an aftermath half) with this X, paying from the pool
/// (rule 709.3).
pub fn try_cast_half(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    half: SplitHalf,
    targets: Vec<Target>,
    x: u32,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(player, card)
            .half(half)
            .targets(targets)
            .x(x)
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    )
}

/// `player` casts the first half of the split card with this oracle id
/// from their hand, paying from the pool.
pub fn cast_first_half(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
) -> GameState {
    let id = s
        .find_in_hand(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s hand"));
    try_cast_half(s, player, id, SplitHalf::Left, targets, 0).unwrap_or_else(|e| panic!("{e}"))
}

/// `player` casts the aftermath half (the second) of the split card with
/// this oracle id from their graveyard with this X, paying from the pool
/// (rule 702.127a).
pub fn cast_aftermath(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    x: u32,
) -> GameState {
    let id = s
        .find_in_graveyard(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s graveyard"));
    try_cast_half(s, player, id, SplitHalf::Right, targets, x).unwrap_or_else(|e| panic!("{e}"))
}

/// `player` unlocks `door` of `room`, paying from the pool (rules 709.5e,
/// 116.2m).
pub fn unlock_door(s: &GameState, player: PlayerId, room: ObjectId, door: SplitHalf) -> GameState {
    act(
        s,
        GameAction::unlock(player, room, door, Payment::from_pool()),
    )
}

// ----- Preparation (rule 723) -----------------------------------------------

/// The copy of `permanent`'s prepare spell in exile (rule 723.3c).
pub fn prepared_copy(s: &GameState, permanent: ObjectId) -> ObjectId {
    let copy = s
        .object(permanent)
        .unwrap()
        .prepared
        .unwrap_or_else(|| panic!("{} isn't prepared", s.object(permanent).unwrap().card.name));
    assert_eq!(s.object(copy).unwrap().zone, Zone::Exile);
    copy
}

/// Whether `permanent` has the prepared designation (rule 723.3a).
pub fn is_prepared(s: &GameState, permanent: ObjectId) -> bool {
    s.object(permanent).unwrap().prepared.is_some()
}

/// `player` casts the copy of `permanent`'s prepare spell from exile
/// (rule 723.3c).
pub fn cast_prepared(
    s: &GameState,
    player: PlayerId,
    permanent: ObjectId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let copy = prepared_copy(s, permanent);
    cast_from(s, player, copy, targets, payment)
}

// ----- Double-faced cards (rule 712) -----------------------------------------

/// `player` casts the back face of the modal double-faced card `card` from
/// their hand (rule 712.8b).
pub fn try_cast_back_face(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    let card = s
        .find_in_hand(player, card)
        .unwrap_or_else(|| panic!("{card} not in {player}'s hand"));
    apply(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(payment)
            .back_face(true)
            .build(),
        &ApplyFlags::NONE,
    )
}

/// The name of the face of `id` that's up (rule 712.6c-e).
pub fn face_name(s: &GameState, id: ObjectId) -> String {
    s.characteristics(id).unwrap().name
}

// ----- Adventurer cards (rule 716) ------------------------------------------

/// `player` casts `card` (any zone) as its Adventure (rule 716.3), with no
/// X and no mode.
pub fn cast_adventure(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(payment)
            .adventure(true)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Omen cards (rule 721) ------------------------------------------------

/// `player` casts `card` (any zone) as its Omen (rule 721.3), with no X and
/// no mode.
pub fn cast_omen(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    targets: Vec<Target>,
    payment: Payment,
) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::cast(player, card)
            .targets(targets)
            .payment(payment)
            .omen(true)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ----- Discarding (for mayhem, rule 702.187) --------------------------------

/// A test artifact with "{0}, Discard a card: You gain 1 life": a way for
/// player 0 to discard a card of their choice at instant speed.
pub fn discarder() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-discarder"), "Discarder", "{0}").with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::gain_life(1))
            .with_text("Discard a card: You gain 1 life."),
    )
}

/// Player 0 discards `card` with the `discarder()` they control (and gains
/// 1 life).
pub fn discard_for_life(s: &GameState, card: ObjectId) -> GameState {
    let discarder = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        s,
        P0,
        discarder,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// The index of `source`'s ability whose oracle text contains `fragment`
/// (as `activate` counts it: every ability the object has now), so a test
/// needn't count keywords, statics and triggers before it.
pub fn ability_index(s: &GameState, source: ObjectId, fragment: &str) -> usize {
    s.abilities_of(source)
        .iter()
        .position(|a| match a {
            Ability::Activated(a) => a.text.as_deref().is_some_and(|t| t.contains(fragment)),
            Ability::Triggered(t) => t.text.as_deref().is_some_and(|t| t.contains(fragment)),
            // Keywords that are activated abilities carry no text of their
            // own here: find them by the keyword's name.
            Ability::Equip(_) | Ability::EquipWith(_) => "Equip".contains(fragment),
            Ability::EquipPlaneswalker(_) => "Equip planeswalker".contains(fragment),
            Ability::Cycling { .. } => "cycling".contains(&fragment.to_lowercase()),
            Ability::Embalm(_) => "Embalm".contains(fragment),
            Ability::Eternalize { text, .. } => {
                text.as_deref().unwrap_or("Eternalize").contains(fragment)
            }
            Ability::Unearth(_) | Ability::UnearthWith(_) => "Unearth".contains(fragment),
            Ability::Encore(_) => "Encore".contains(fragment),
            Ability::Scavenge(_) => "Scavenge".contains(fragment),
            Ability::Ninjutsu(_) => "Ninjutsu".contains(fragment),
            Ability::CommanderNinjutsu(_) => "Commander ninjutsu".contains(fragment),
            Ability::Craft(_) => "Craft".contains(fragment),
            // Reconfigure's two abilities (702.151a): "Reconfigure" finds
            // the attach one, "Unattach" the other.
            Ability::Reconfigure { unattach, .. } => {
                if *unattach {
                    "Unattach".contains(fragment)
                } else {
                    "Reconfigure".contains(fragment)
                }
            }
            _ => false,
        })
        .unwrap_or_else(|| panic!("no ability with text {fragment:?} on {source:?}"))
}

/// The position at the start of `player`'s next upkeep, its triggers on the
/// stack (or their targets asked for), from the other player's end step.
/// Both players get a library to draw from.
pub fn at_upkeep_of(scenario: Scenario, player: PlayerId) -> GameState {
    let other = if player == P0 { P1 } else { P0 };
    let s = scenario
        .turn(2)
        .active_player(other)
        .step(Step::End)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    advance_until(&s, |s| {
        s.turn.active_player == player && s.turn.step == Step::Upkeep
    })
}

/// The first card in `player`'s library with the given oracle id.
pub fn find_in_library(s: &GameState, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
    s.player(player).library.iter().copied().find(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
    })
}

// ----- Rolling dice (rule 706) --------------------------------------------------

/// The same game, whose next rolls of d`sides` are `naturals`, in order.
pub fn next_rolls(s: &GameState, sides: u64, naturals: &[u64]) -> GameState {
    let seed = (0..1_000_000u64)
        .find(|seed| {
            let mut r = mtg_engine_core::rng::Rng::new(*seed);
            naturals.iter().all(|n| r.below(sides) + 1 == *n)
        })
        .expect("a seed");
    let mut s = s.clone();
    s.rng = mtg_engine_core::rng::Rng::new(seed);
    s
}

/// Who chooses about a roll (`Decision::DiceRolled`), the results they see,
/// and what they may do.
pub fn dice_options(
    s: &GameState,
) -> (
    PlayerId,
    Vec<i32>,
    Vec<mtg_engine_core::mechanics::dice::RollOption>,
) {
    match &s.pending {
        Some(Decision::DiceRolled {
            player,
            results,
            options,
            ..
        }) => (*player, results.clone(), options.clone()),
        other => panic!("no dice to choose about: {other:?}"),
    }
}

/// Answers it with the first option like this one.
pub fn dice_answer(
    s: &GameState,
    like: impl Fn(&mtg_engine_core::mechanics::dice::RollOption) -> bool,
) -> GameState {
    assert_prompt_readable("dice", s);
    assert_prompt_from_catalog("dice", s);
    let (player, _, options) = dice_options(s);
    let i = options.iter().position(like).expect("offered");
    option(s, player, i)
}

// ----- Combat damage to a player (renown, rule 702.112) ------------------------

/// P0 attacks P1 with `attacker` (from P0's main phase), nobody blocks, and
/// the game runs to the combat damage step's first priority, with its
/// triggers on the stack.
pub fn hit_unblocked(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[attacker], P1);
    advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    })
}

/// Whether the permanent is renowned (rule 702.112b).
pub fn is_renowned(s: &GameState, id: ObjectId) -> bool {
    let filter = ObjectFilter::permanent().renowned(true);
    s.objects_matching(&filter, P0, None).contains(&id)
}

/// Whether the permanent is monstrous (rule 701.37b).
pub fn is_monstrous(s: &GameState, id: ObjectId) -> bool {
    let filter = ObjectFilter::permanent().monstrous(true);
    s.objects_matching(&filter, P0, None).contains(&id)
}

/// Whether the permanent is solved (rule 720.3b: a solved Case).
pub fn is_solved(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.solved)
}

/// Passes to the active player's end step (where a Case's "To solve"
/// ability triggers, rule 720.3a) and resolves everything that triggered
/// there, stopping at a decision.
pub fn through_end_step(s: &GameState) -> GameState {
    let mut s = advance_until(s, |s| s.turn.step == Step::End && s.priority.is_some());
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Passes to the next turn's upkeep, so "until end of turn" is over, resolving
/// whatever triggers on the way.
pub fn to_next_turn(s: &GameState) -> GameState {
    let turn = s.turn.number;
    advance_until(&through_end_step(s), |s| {
        s.turn.number > turn && s.priority.is_some()
    })
}

/// Why `text`, a string the engine hands a client (a decision's
/// description, a label, a log line, an error message), looks like Rust
/// `Debug` output or is otherwise unreadable, or `None` when it reads as
/// words: no `{ `, `::`, `Some(`, `PlayerId(`, `ObjectId(`, no CamelCase or
/// snake_case identifier, no empty or space-led text, and no stand-in for
/// words the engine doesn't have (`effect-other`).
pub fn unreadable(text: &str) -> Option<String> {
    for marker in [
        "{ ",
        " }",
        "::",
        "Some(",
        "None",
        "PlayerId(",
        "ObjectId(",
        "[]",
        "\\\"",
    ] {
        if text.contains(marker) {
            return Some(format!("contains {marker:?}"));
        }
    }
    if text.trim().is_empty() {
        return Some("is empty".into());
    }
    if text.to_lowercase().contains("what the card says") {
        return Some("says nothing of what happens".into());
    }
    if text.starts_with(' ') || text.contains("  ") || text.contains(" ,") {
        return Some("has a missing word".into());
    }
    for word in text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if word.contains('_') && word.chars().any(|c| c.is_alphabetic()) {
            return Some(format!("has the identifier {word:?}"));
        }
        let chars: Vec<char> = word.chars().collect();
        // "PrecombatMain", "DeclareAttackers": a lowercase letter followed
        // by an uppercase one inside a word, unless a card's name has the
        // word ("SeeD", "PuPu") or it's a flavor word (207.2d).
        if chars
            .windows(2)
            .any(|w| w[0].is_lowercase() && w[1].is_uppercase())
            && !card_name_words().contains(word)
            && !FLAVOR_WORDS.contains(&word)
        {
            return Some(format!("has the identifier {word:?}"));
        }
    }
    None
}

/// Why `text`, rendered within `i18n::marking_words` (every message wrapped
/// in `⟦…⟧`), isn't one whole message from the catalog, or `None` when it is: it must open with
/// a message and close with the same one. Words outside any message were
/// written outside the catalog; two messages side by side were put
/// together outside it.
pub fn not_from_catalog(text: &str) -> Option<String> {
    if !text.starts_with('⟦') {
        return Some("starts outside a message".into());
    }
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '⟦' => depth += 1,
            '⟧' => {
                depth -= 1;
                if depth == 0 && at + c.len_utf8() < text.len() {
                    return Some("has words after its message ends".into());
                }
            }
            _ => {}
        }
    }
    (depth != 0).then(|| "has an unclosed message".into())
}

/// Panics unless the refusal `e` (`what` says where it came from) shows,
/// within `i18n::marking_words`, as one whole message of the catalog, its
/// reason (if it has one) too: a message of its own, never plain text.
pub fn assert_refusal_from_catalog(what: &str, e: &InvalidAction) {
    let shown = mtg_engine::i18n::marking_words(|| e.to_string());
    if let Some(why) = not_from_catalog(&shown) {
        panic!("{what}: refusal {shown:?} {why}");
    }
    let reason = match e {
        InvalidAction::CannotPayCost { reason }
        | InvalidAction::IllegalAttacker { reason, .. }
        | InvalidAction::IllegalBlocker { reason, .. }
        | InvalidAction::InvalidChoice { reason }
        | InvalidAction::InvalidReplacementOrder { reason, .. } => reason,
        _ => return,
    };
    assert_ne!(
        reason.key, "verbatim",
        "{what}: refusal {shown:?} has a plain-text reason"
    );
    let reason = mtg_engine::i18n::marking_words(|| reason.render());
    if let Some(why) = not_from_catalog(&reason) {
        panic!("{what}: refusal reason {reason:?} {why}");
    }
}

/// Flavor words (rule 207.2d) written like an identifier.
const FLAVOR_WORDS: &[&str] = &["RadAway"];

/// Every word of an implemented card's name.
fn card_name_words() -> &'static std::collections::HashSet<String> {
    static WORDS: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    WORDS.get_or_init(|| {
        mtg_engine::registry::implemented()
            .iter()
            .flat_map(|(_, name)| {
                name.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect()
    })
}

/// Panics if `text` (`what` says where it came from) is unreadable.
pub fn assert_readable(what: &str, text: &str) {
    if let Some(why) = unreadable(text) {
        panic!("{what}: {text:?} {why}");
    }
}

/// Every string a serialized client-facing value (a decision, a query's
/// answer) carries as text to show — the fields named `description`,
/// `detail`, `label`, `labels`, `prompt`, `text`, `reason`, `message`,
/// `keyword_names`, `face_down`, `chosen`, `mode_labels`, `step_name`,
/// `phase_name` and the other label fields the queries add, at any depth
/// — checked with `assert_readable`. Other strings are data (enum tags,
/// names, subtypes) a client reads, not shows.
pub fn assert_json_readable(what: &str, value: &serde_json::Value) {
    fn strings(what: &str, value: &serde_json::Value) {
        match value {
            serde_json::Value::String(text) => assert_readable(what, text),
            serde_json::Value::Array(items) => items.iter().for_each(|i| strings(what, i)),
            _ => {}
        }
    }
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                assert_json_readable(what, item);
            }
        }
        serde_json::Value::Object(fields) => {
            for (key, item) in fields {
                // `chosen` is text as `PermanentView`'s list of choices in
                // words; a single tag under that name is data (a pile
                // choice's `CardDestination`, "FaceUp").
                let data_tag = key == "chosen" && item.is_string();
                if CLIENT_TEXT_FIELDS.contains(&key.as_str()) && !data_tag {
                    strings(&format!("{what} ({key})"), item);
                }
                assert_json_readable(what, item);
            }
        }
        _ => {}
    }
}

/// Panics unless every log entry of `s`, and every word of its
/// replacement-order choices, is one whole message from the catalog
/// (`not_from_catalog`).
pub fn assert_log_from_catalog(what: &str, s: &GameState) {
    let (log, choices) = mtg_engine::i18n::marking_words(|| {
        (
            mtg_engine::queries::log_text(s),
            mtg_engine::queries::replacement_choice_text(s),
        )
    });
    let choice_words = choices
        .into_iter()
        .flat_map(|c| std::iter::once(c.event).chain(c.effects));
    for line in log.into_iter().chain(choice_words) {
        if let Some(why) = not_from_catalog(&line) {
            panic!("{what}: log {line:?} {why}");
        }
    }
}

/// The client-facing text of a state: its log and its pending decision
/// (the decision's descriptions and `queries::choice_labels`), what asks it,
/// the stack and the effects shown by the players, checked with
/// `assert_readable`.
pub fn assert_state_readable(what: &str, s: &GameState) {
    for line in mtg_engine::queries::log_text(s) {
        assert_readable(&format!("{what}: log"), &line);
    }
    if let Some(d) = &s.pending {
        let json = serde_json::to_value(d).expect("a decision serializes");
        assert_json_readable(&format!("{what}: pending decision"), &json);
    }
    assert_prompt_readable(what, s);
    for item in mtg_engine::queries::stack_view(s, None) {
        assert_item_readable(&format!("{what}: stack"), &item);
    }
    let asker = mtg_engine::queries::request(s).and_then(|r| r.asker);
    if let Some(asker) = &asker {
        assert_item_readable(&format!("{what}: asker"), asker);
    }
    // What a spell or ability asks is shown with it.
    use mtg_engine::Decision as D;
    let asks = matches!(
        s.pending,
        Some(
            D::TriggerTargets { spell: None, .. } | D::TriggerMode { .. } | D::EffectChoice { .. }
        )
    );
    assert!(
        asker.is_some() || !asks,
        "{what}: nothing asks {:?}",
        s.pending
    );
    for effect in mtg_engine::queries::effects_view(s, None) {
        let what = format!("{what}: effect {:?}", effect.label);
        let words = [effect.when, effect.duration, effect.source_name];
        for text in words.into_iter().flatten().chain([effect.label]) {
            assert_readable(&what, &text);
        }
        // Some do nothing by themselves (energy) and have no text.
        if !effect.text.is_empty() {
            assert_readable(&what, &effect.text);
        }
    }
}

/// A spell's or ability's words on the stack: an ability says what it does.
fn assert_item_readable(what: &str, item: &mtg_engine::queries::StackItemView) {
    let what = format!("{what} {:?}", item.label);
    assert_readable(&what, &item.label);
    if item.kind != mtg_engine::queries::StackItemKind::Spell {
        assert!(item.text.is_some(), "{what}: an ability without text");
    }
    for text in item.text.iter().chain(&item.source_name) {
        assert_readable(&what, text);
    }
    for target in &item.targets {
        assert_readable(&what, &target.label);
    }
}

/// The pending decision has its description in words
/// (`queries::pending_description`, none without a decision), and each
/// of its option labels (`queries::choice_labels`) reads as words. Each is
/// one whole message (`assert_prompt_from_catalog`).
pub fn assert_prompt_readable(what: &str, s: &GameState) {
    let Some(_) = &s.pending else {
        assert_eq!(mtg_engine::queries::pending_description(s), None, "{what}");
        return;
    };
    let description = mtg_engine::queries::pending_description(s)
        .unwrap_or_else(|| panic!("{what}: a pending decision without a description"));
    let json = serde_json::to_value(&description).expect("a description serializes");
    assert_json_readable(&format!("{what}: decision description"), &json);
    for label in mtg_engine::queries::choice_labels(s) {
        // One without words is of something the decision lists itself.
        if !label.is_empty() {
            assert_readable(&format!("{what}: choice label"), &label);
        }
    }
    assert_every_option_shown(what, s);
    assert_prompt_from_catalog(what, s);
}

/// Panics unless every option the pending decision offers has words or
/// something to show for it.
pub fn assert_every_option_shown(what: &str, s: &GameState) {
    use mtg_engine::queries::Asked;
    let Some(Asked::Option {
        options,
        labels,
        shows,
    }) = mtg_engine::queries::request(s).map(|r| r.asked)
    else {
        return;
    };
    for o in options {
        assert!(
            shows.get(o).is_some() || labels.get(o).is_some_and(|l| !l.is_empty()),
            "{what}: option {o} has no words: {:?}",
            s.pending
        );
    }
}

/// Panics unless the pending decision's description (for the
/// player deciding and for the other player's view) and its option labels
/// are each one whole message from the catalog (`not_from_catalog`).
pub fn assert_prompt_from_catalog(what: &str, s: &GameState) {
    let Some(decision) = &s.pending else {
        return;
    };
    let other = s
        .players
        .iter()
        .map(|p| p.id)
        .find(|p| *p != decision.player());
    let check = |at: &str, text: &str| {
        if let Some(why) = not_from_catalog(text) {
            panic!("{what}: {at} {text:?} {why} (decision {decision:?})");
        }
    };
    mtg_engine::i18n::marking_words(|| {
        for viewer in [None, other] {
            let d = mtg_engine::queries::pending_description_for(s, viewer)
                .unwrap_or_else(|| panic!("{what}: a pending decision without a description"));
            check("decision text", &d.text);
            if let Some(source) = &d.source {
                check("decision source", source);
            }
            if let Some(detail) = &d.detail {
                check("decision detail", detail);
            }
        }
        // An option without words has a blank label.
        for label in mtg_engine::queries::choice_labels(s) {
            if !label.is_empty() {
                check("choice label", &label);
            }
        }
    });
}

/// The fields of a client-facing value that hold text to show
/// (`assert_json_readable`).
pub const CLIENT_TEXT_FIELDS: &[&str] = &[
    "description",
    "detail",
    "keyword_names",
    "face_down",
    "chosen",
    "mode_labels",
    "step_name",
    "phase_name",
    "step_label",
    "added_name",
    "marks",
    "extra_turns_label",
    "done_label",
    "skip_label",
    "counter_labels",
    "none_label",
    "limit_label",
    "warning",
    "cost_label",
    "modes_prompt",
    "alternative_label",
    "mana_prompt",
    "protector_label",
    "attacks",
    "faces",
    "front",
    "back",
    "halves",
    "adventure",
    "modes",
    "modes_with_teamwork",
    "teamwork",
    "x",
    "kickers",
    "life_or_pay",
    "offspring",
    "gift",
    "optional_cost",
    "flash_surcharge",
    "own_flash",
    "flashback",
    "plotted",
    "phyrexian",
    "foretell",
    "foretell_detail",
    "plots",
    "plot_detail",
    "suspend",
    "suspend_detail",
    "label",
    "labels",
    "prompt",
    "text",
    "reason",
    "message",
];

/// Fields of `CastInfo` named like text fields that hold data (mana
/// costs: "{1}{R}", a kicker's cost), not words to show.
const CAST_INFO_DATA: &[&str] = &[
    "kickers",
    "offspring",
    "flashback",
    "foretell",
    "plots",
    "suspend",
    "life_or_pay",
    "flash_surcharge",
];

/// Every string of a client-facing value's text fields (as
/// `assert_json_readable` finds them), rendered within `i18n::marking_words`,
/// is one whole message or piece of card text (`not_from_catalog`): each
/// failure, with `what` and where.
pub fn json_not_from_catalog(what: &str, value: &serde_json::Value) -> Vec<String> {
    fn strings(what: &str, value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(text) => {
                if let Some(why) = not_from_catalog(text) {
                    out.push(format!("{what}: {text:?} {why}"));
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|i| strings(what, i, out)),
            _ => {}
        }
    }
    fn walk(what: &str, value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Array(items) => items.iter().for_each(|i| walk(what, i, out)),
            serde_json::Value::Object(fields) => {
                let cast_info = fields.contains_key("labels") && fields.contains_key("has_x");
                for (key, item) in fields {
                    let data_tag = key == "chosen" && item.is_string();
                    let data = cast_info && CAST_INFO_DATA.contains(&key.as_str());
                    if CLIENT_TEXT_FIELDS.contains(&key.as_str()) && !data_tag && !data {
                        strings(&format!("{what} ({key})"), item, out);
                    }
                    walk(what, item, out);
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    walk(what, value, &mut out);
    out
}

/// Casts `card` from hand, paying from the pool, and resolves it.
pub fn play(s: &GameState, player: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    resolve_top(&cast(s, player, card, targets, Payment::from_pool()))
}

/// Casts the card from hand face down for {3} (rule 702.37c) from the pool
/// and resolves it: the state and the face-down creature.
pub fn play_face_down(s: &GameState, player: PlayerId, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(player, card).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let before = s.permanents_controlled_by(player);
    let s = resolve_top(&cast_from(s, player, id, vec![], morph).unwrap());
    let new = |id: &ObjectId| !before.contains(id);
    let id = s
        .permanents_controlled_by(player)
        .into_iter()
        .find(new)
        .unwrap();
    (s, id)
}

/// Turns the player's face-down creature face up for its morph cost (rule
/// 702.37e) from the pool, X (if any) being `x`; its triggers are still to
/// come.
pub fn turn_face_up(s: &GameState, player: PlayerId, permanent: ObjectId, x: u32) -> GameState {
    act(
        s,
        GameAction::TurnFaceUp {
            player,
            permanent,
            payment: Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            },
            x,
        },
    )
}

/// Activates the ability of the player's permanent `card` with `fragment` in
/// its text, paying from the pool; it's left on the stack.
pub fn use_ability(
    s: &GameState,
    player: PlayerId,
    card: &OracleId,
    fragment: &str,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = bf(s, player, card);
    let i = ability_index(s, id, fragment);
    activate(s, player, id, i, targets, Payment::from_pool())
}

/// The player's (first) permanent that is this card.
pub fn bf(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't on {player:?}'s battlefield"))
}

/// A {0} artifact with "You may cast this card from the command zone", for
/// `Scenario::card_in_command_zone`: a commander `with_commanders` counts.
pub fn test_commander() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-commander"), "Test Commander", "{0}")
        .with_ability(Ability::may_cast_this_from(FilterZone::Command))
}

/// `player` casts `n` of their `test_commander`s from the command zone.
pub fn cast_test_commanders(s: &GameState, player: PlayerId, n: usize) -> GameState {
    (0..n).fold(s.clone(), |s, _| {
        let commander = |id: &ObjectId| {
            s.object(*id)
                .is_some_and(|o| o.owner == player && o.card.name == "Test Commander")
        };
        let card = s.command.iter().copied().find(commander).unwrap();
        resolve_top(&cast_from(&s, player, card, vec![], Payment::default()).unwrap())
    })
}

/// The creature's power and toughness.
pub fn pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

/// Cycles the card in the player's hand (rule 702.29) from the pool; its
/// cycling ability, under any trigger, is left on the stack.
pub fn cycle(s: &GameState, player: PlayerId, card: &OracleId) -> GameState {
    let id = s.find_in_hand(player, card).unwrap();
    let i = ability_index(s, id, "Cycling");
    activate(s, player, id, i, vec![], Payment::from_pool()).unwrap()
}

/// A payment from the pool that also taps these untapped permanents as a cost.
pub fn tapping(permanents: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(permanents.to_vec())],
        ..Payment::from_pool()
    }
}

/// A payment from the pool that also sacrifices this permanent as a cost.
pub fn sacrificing(permanent: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(permanent)],
        ..Payment::from_pool()
    }
}

/// The card as it would be if every object were a commander: `Predicate::
/// Commander`, which matches nothing in a two-player game (rule 903.3), is
/// left out of its filters. For testing what a Background gives, or any
/// other text about commanders; test the card itself too.
pub fn with_commanders(card: &OracleId) -> CardDefinition {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Array(all) => {
                all.retain(|x| x != "Commander");
                all.iter_mut().for_each(strip);
            }
            serde_json::Value::Object(fields) => fields.values_mut().for_each(strip),
            _ => {}
        }
    }
    let card = registry::card(card).expect("an implemented card");
    let mut json = serde_json::to_value(&card).unwrap();
    strip(&mut json);
    let stripped: CardDefinition = serde_json::from_value(json).unwrap();
    assert_ne!(stripped, card, "{} says nothing of commanders", card.name);
    stripped
}
