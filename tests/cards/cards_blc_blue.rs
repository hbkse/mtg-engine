//! Behaviour tests for the blue Bloomburrow Commander (BLC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// An instant with this mana cost that gains its caster 1 life.
fn instant(cost: &str) -> CardDefinition {
    CardDefinition::instant(OracleId::new("blc-instant"), "Test Instant", cost)
        .spell(vec![], Effect::gain_life(1))
}

fn cast_instant(s: &GameState, player: PlayerId) -> GameState {
    let card = s.find_in_hand_named(player, "Test Instant").unwrap();
    cast_from(s, player, card, vec![], Payment::from_pool()).unwrap()
}

// ----- Fortune Teller's Talent ---------------------------------------------------

fn top(s: &GameState, p: PlayerId) -> ObjectId {
    *s.player(p).library.first().unwrap()
}

fn cast_top(s: &GameState, payment: Payment) -> Result<GameState, InvalidAction> {
    cast_from(s, P0, top(s, P0), vec![], payment)
}

fn play_top(s: &GameState) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::play_land(P0, top(s, P0)).build(),
        &ApplyFlags::NONE,
    )
}

/// Levels are gained in order; level 1 gives no permission to play.
#[test]
fn fortune_tellers_talent_levels_up_in_order() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[FORTUNE_TELLERS_TALENT])
        .card_in_hand(P0, instant("{0}"))
        .library(P0, &[FOREST, FOREST])
        .build();
    let class = bf(&s, P0, &FORTUNE_TELLERS_TALENT);
    let up = |s: &GameState, level: &str| {
        let i = ability_index(s, class, level);
        activate(s, P0, class, i, vec![], Payment::from_pool())
    };
    assert!(up(&s, "Level 3").is_err(), "not level 2 yet");
    let s = resolve_top(&cast_instant(&s, P0));
    assert!(play_top(&s).is_err(), "level 1");
    let s = resolve_top(&up(&s, "Level 2").unwrap());
    assert!(up(&s, "Level 2").is_err());
    assert!(play_top(&s).is_ok());
    let s = resolve_top(&up(&s, "Level 3").unwrap());
    assert!(play_top(&s).is_ok(), "the level 2 ability stays");
}

/// Level 2: the top card can be played, land or spell, only once you've
/// cast a spell this turn; an opponent's spell doesn't count.
#[test]
fn fortune_tellers_talent_plays_the_top_card_after_a_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[FORTUNE_TELLERS_TALENT])
        .class_level(P0, &FORTUNE_TELLERS_TALENT, 2)
        .card_in_hand(P0, instant("{0}"))
        .card_in_hand(P1, instant("{0}"))
        .library(P0, &[GRIZZLY_BEARS, FOREST, OPT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let paid = Payment::from_pool;
    assert!(cast_top(&s, paid()).is_err(), "no spell cast yet");
    let theirs = act(&s, GameAction::pass(P0));
    let theirs = resolve_stack(&cast_instant(&theirs, P1));
    assert!(cast_top(&theirs, paid()).is_err(), "the opponent's spell");
    let s = resolve_top(&cast_instant(&s, P0));
    let s = resolve_top(&cast_top(&s, paid()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = play_top(&s).unwrap();
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

/// Level 3: {2} less for spells cast from anywhere but the hand, generic
/// mana only.
#[test]
fn fortune_tellers_talent_makes_spells_from_elsewhere_cheaper() {
    let at = |level: u32, blue: u32| {
        let s = Scenario::new()
            .battlefield(P0, &[FORTUNE_TELLERS_TALENT])
            .class_level(P0, &FORTUNE_TELLERS_TALENT, level)
            .card_in_hand(P0, instant("{0}"))
            .hand(P0, &[DIVINATION])
            .library(P0, &[DIVINATION, FOREST, FOREST])
            .mana(P0, ManaType::Blue, blue)
            .build();
        resolve_top(&cast_instant(&s, P0))
    };
    // Divination is {2}{U}.
    assert!(cast_top(&at(2, 1), Payment::from_pool()).is_err());
    assert!(cast_top(&at(3, 1), Payment::from_pool()).is_ok());
    assert!(
        cast_top(&at(3, 0), Payment::from_pool()).is_err(),
        "the {{U}}"
    );
    let from_hand = |s: &GameState| try_cast(s, P0, &DIVINATION, vec![], Payment::from_pool());
    assert!(from_hand(&at(3, 1)).is_err(), "from the hand");
    assert!(from_hand(&at(3, 3)).is_ok());
}

// ----- Pollywog Prodigy ----------------------------------------------------------

/// Whether P1's instant with this cost makes the Prodigy, with this many
/// +1/+1 counters, trigger.
fn pollywog_triggers(counters: u32, cost: &str) -> bool {
    let mut scenario = plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[POLLYWOG_PRODIGY])
        .card_in_hand(P1, instant(cost));
    if counters > 0 {
        scenario = scenario.counters(P0, &POLLYWOG_PRODIGY, CounterKind::PlusOnePlusOne, counters);
    }
    cast_instant(&scenario.build(), P1).stack.len() == 2
}

/// The mana value must be less than its power as the spell is cast.
#[test]
fn pollywog_prodigy_compares_mana_value_with_its_power() {
    assert!(pollywog_triggers(0, "{0}"), "0 is less than 1");
    assert!(!pollywog_triggers(0, "{1}"), "1 isn't less than 1");
    assert!(pollywog_triggers(1, "{1}"));
    assert!(!pollywog_triggers(1, "{U}{U}"));
}

/// Evolve; creature spells and your own spells don't make you draw. The
/// draw comes even if the Prodigy is gone by then (its ruling).
#[test]
fn pollywog_prodigy_evolves_and_draws() {
    let removal = CardDefinition::instant(OracleId::new("blc-removal"), "Removal", "{2}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature().subtype("Frog"))),
    );
    let s = plenty(plenty(Scenario::new(), P0), P1)
        .battlefield(P0, &[POLLYWOG_PRODIGY])
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, instant("{0}"))
        .card_in_hand(P1, instant("{1}"))
        .card_in_hand(P1, removal)
        .unknown_library(P0, 3)
        .build();
    let pollywog = bf(&s, P0, &POLLYWOG_PRODIGY);
    let s = resolve_top(&cast_instant(&s, P0));
    assert!(s.stack.is_empty(), "your own spell");
    let s = resolve_stack(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, pollywog), (2, 4), "evolved");
    let s = cast_instant(&act(&s, GameAction::pass(P0)), P1);
    assert_eq!(s.stack.len(), 2);
    let removal = s.find_in_hand_named(P1, "Removal").unwrap();
    let s = cast_from(&s, P1, removal, vec![], Payment::from_pool()).unwrap();
    // Removal costs {2}: not less than its power, so only one draw waits.
    assert_eq!(s.stack.len(), 3);
    let s = resolve_top(&s);
    assert!(s.object(pollywog).is_none());
    let s = resolve_stack(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "drew for the opponent's spell");
}

#[test]
fn pollywog_prodigy_ignores_creature_spells() {
    let creature = CardDefinition::creature(
        OracleId::new("blc-free-creature"),
        "Free Creature",
        "{0}",
        &["Bear"],
        1,
        1,
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[POLLYWOG_PRODIGY])
        .card_in_hand(P1, creature)
        .build();
    let card = s.find_in_hand_named(P1, "Free Creature").unwrap();
    let s = cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1);
}

// ----- Twenty-Toed Toad ----------------------------------------------------------

/// The Toad attacking with `others` Grizzly Bears, `counters` +1/+1
/// counters on it and `hand` cards in P0's hand, every trigger resolved.
fn toad_attacks(others: usize, counters: u32, hand: usize) -> GameState {
    let mut scenario = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TWENTY_TOED_TOAD])
        .battlefield(P0, &vec![GRIZZLY_BEARS; others])
        .unknown_hand(P0, hand)
        .unknown_library(P0, 5);
    if counters > 0 {
        scenario = scenario.counters(P0, &TWENTY_TOED_TOAD, CounterKind::PlusOnePlusOne, counters);
    }
    let s = scenario.build();
    let all = s.permanents_controlled_by(P0);
    resolve_stack(&attack(&s, P0, &all, P1))
}

#[test]
fn twenty_toed_toad_grows_and_draws_with_two_attackers() {
    let s = toad_attacks(1, 0, 0);
    assert_eq!(pt(&s, bf(&s, P0, &TWENTY_TOED_TOAD)), (4, 4));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(!s.is_finished());
    let s = toad_attacks(0, 0, 0);
    assert_eq!(pt(&s, bf(&s, P0, &TWENTY_TOED_TOAD)), (3, 3), "alone");
    assert_eq!(s.player(P0).hand.len(), 0);
}

#[test]
fn twenty_toed_toad_wins_with_twenty_counters_or_cards() {
    let won = GameStatus::Finished { winner: Some(P0) };
    assert!(!toad_attacks(0, 19, 19).is_finished());
    assert_eq!(toad_attacks(0, 20, 0).status, won);
    assert_eq!(toad_attacks(0, 0, 20).status, won);
}

/// Its last ability always triggers: the counters are counted only as it
/// resolves (its ruling).
#[test]
fn twenty_toed_toad_counts_as_the_ability_resolves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TWENTY_TOED_TOAD])
        .unknown_hand(P0, 19)
        .hand(P0, &[OPT])
        .mana(P0, ManaType::Blue, 1)
        .unknown_library(P0, 5)
        .build();
    let toad = bf(&s, P0, &TWENTY_TOED_TOAD);
    let s = attack(&s, P0, &[toad], P1);
    assert_eq!(s.stack.len(), 1);
    // Twenty cards as it triggers, nineteen while Opt is on the stack;
    // Opt draws the twentieth before the trigger resolves.
    let s = cast(&s, P0, &OPT, vec![], Payment::from_pool());
    assert_eq!(s.player(P0).hand.len(), 19);
    let s = keep_all(&resolve_top(&s));
    assert_eq!(
        resolve_top(&s).status,
        GameStatus::Finished { winner: Some(P0) }
    );
}

/// The maximum hand size is twenty, in the cleanup step.
#[test]
fn twenty_toed_toad_raises_the_maximum_hand_size() {
    let end = |hand: usize| {
        let s = Scenario::new()
            .step(Step::End)
            .battlefield(P0, &[TWENTY_TOED_TOAD])
            .unknown_hand(P0, hand)
            .unknown_library(P1, 3)
            .build();
        let turn = s.turn.number;
        advance_until(&s, |s| s.pending.is_some() || s.turn.number > turn)
    };
    assert!(end(20).pending.is_none());
    assert!(matches!(
        end(21).pending,
        Some(Decision::Discard { count: 1, .. })
    ));
}

/// With power 0 even a mana value of 0 isn't less; X counts as chosen.
#[test]
fn pollywog_prodigy_with_no_power_never_draws() {
    let casts = |minus: u32, plus: u32, cost: &str, x: u32| {
        let mut scenario = plenty(Scenario::new(), P1)
            .active_player(P1)
            .battlefield(P0, &[POLLYWOG_PRODIGY])
            .card_in_hand(P1, instant(cost));
        for (kind, n) in [
            (CounterKind::MinusOneMinusOne, minus),
            (CounterKind::PlusOnePlusOne, plus),
        ] {
            if n > 0 {
                scenario = scenario.counters(P0, &POLLYWOG_PRODIGY, kind, n);
            }
        }
        let s = scenario.build();
        let id = instant(cost).oracle_id.unwrap();
        cast_x(&s, P1, &id, vec![], x, Payment::from_pool())
            .stack
            .len()
            == 2
    };
    assert!(!casts(1, 0, "{0}", 0), "power 0");
    assert!(!casts(2, 0, "{0}", 0), "power -1");
    assert!(casts(0, 1, "{X}", 1));
    assert!(!casts(0, 1, "{X}", 2));
}

/// Rule 608.2h: its counters as it last existed, if it's gone by then.
#[test]
fn twenty_toed_toad_wins_from_the_graveyard() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TWENTY_TOED_TOAD])
        .counters(P0, &TWENTY_TOED_TOAD, CounterKind::PlusOnePlusOne, 20)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let toad = bf(&s, P0, &TWENTY_TOED_TOAD);
    let s = attack(&s, P0, &[toad], P1);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(toad)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &TWENTY_TOED_TOAD).is_none());
    assert_eq!(
        resolve_top(&s).status,
        GameStatus::Finished { winner: Some(P0) }
    );
}
