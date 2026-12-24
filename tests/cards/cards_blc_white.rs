//! Behaviour tests for the white Bloomburrow Commander (BLC) cards, each
//! checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this name the player controls.
fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(p)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == name)
        .count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Jacked Rabbit: ravenous. "This creature enters with X +1/+1 counters on
/// it. If X is 5 or more, draw a card when it enters."
#[test]
fn jacked_rabbit_is_ravenous() {
    for (x, drawn) in [(0, 0), (4, 0), (5, 1)] {
        let s = Scenario::new()
            .hand(P0, &[JACKED_RABBIT])
            .library(P0, &[FOREST; 3])
            .mana(P0, ManaType::White, 2 + x)
            .build();
        let s = cast_x(&s, P0, &JACKED_RABBIT, vec![], x, Payment::from_pool());
        let s = resolve_stack(&s);
        let rabbit = bf(&s, P0, &JACKED_RABBIT);
        assert_eq!(pt(&s, rabbit), (1 + x as i32, 2 + x as i32));
        assert_eq!(s.player(P0).hand.len(), drawn, "X = {x}");
    }
}

/// "Whenever this creature attacks, create a number of 1/1 white Rabbit
/// creature tokens equal to this creature's power": its power as the ability
/// resolves, or as it last existed.
#[test]
fn jacked_rabbit_makes_rabbits_equal_to_its_power() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JACKED_RABBIT])
        .counters(P0, &JACKED_RABBIT, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let rabbit = bf(&s, P0, &JACKED_RABBIT);
    let s = attack(&s, P0, &[rabbit], P1);
    let alive = resolve_top(&s);
    assert_eq!(named(&alive, P0, "Rabbit Token"), 3);
    let token = alive.find_on_battlefield_named(P0, "Rabbit Token").unwrap();
    assert_eq!(pt(&alive, token), (1, 1));

    let killed = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(rabbit)],
        Payment::from_pool(),
    );
    let killed = resolve_top(&resolve_top(&killed));
    assert!(killed.find_on_battlefield(P0, &JACKED_RABBIT).is_none());
    assert_eq!(named(&killed, P0, "Rabbit Token"), 3);
}

/// Murmuration: "Birds you control get +1/+1 and have vigilance."
#[test]
fn murmuration_boosts_your_birds() {
    let s = Scenario::new()
        .battlefield(P0, &[MURMURATION, STORM_CROW, BEAR_CUB])
        .battlefield(P1, &[STORM_CROW])
        .build();
    let mine = bf(&s, P0, &STORM_CROW);
    let theirs = bf(&s, P1, &STORM_CROW);
    assert_eq!(pt(&s, mine), (2, 3));
    assert!(s.has_keyword(mine, Keyword::Vigilance));
    assert_eq!(pt(&s, theirs), (1, 2));
    assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    assert_eq!(pt(&s, bf(&s, P0, &BEAR_CUB)), (2, 2));
}

/// "At the beginning of your end step, for each spell you've cast this turn,
/// create a 1/2 blue Bird creature token with flying named Storm Crow":
/// spells cast before Murmuration, itself, and one cast in response, but not
/// an opponent's.
#[test]
fn murmuration_makes_a_storm_crow_for_each_spell_you_cast() {
    let s = Scenario::new()
        .hand(P0, &[MURMURATION, SOL_RING, SHOCK])
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = play(&s, P0, &SOL_RING, vec![]);
    let s = play(&s, P0, &MURMURATION, vec![]);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End && s.priority == Some(P0) && !s.stack.is_empty()
    });
    let two = resolve_top(&s);
    assert_eq!(named(&two, P0, "Storm Crow"), 2);
    let crow = two.find_on_battlefield_named(P0, "Storm Crow").unwrap();
    // 1/2, and Murmuration's +1/+1.
    assert_eq!(pt(&two, crow), (2, 3));
    assert!(two.has_keyword(crow, Keyword::Flying));

    let mine = bf(&s, P0, &MOUNTAIN);
    let theirs = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[mine]),
    );
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::tap(&[theirs]),
    );
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(named(&s, P0, "Storm Crow"), 3);
}

const TONIC: OracleId = OracleId::from_static("test-blc-tonic");

/// A free test instant: "You gain 3 life."
fn tonic() -> CardDefinition {
    CardDefinition::instant(TONIC, "Test Tonic", "{0}").spell(vec![], Effect::gain_life(3))
}

fn perch(gift: bool) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[PERCH_PROTECTION])
        .card_in_hand(P0, tonic())
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::White, 6)
        .build();
    let mut payment = Payment::from_pool();
    if gift {
        payment.additional.push(AdditionalCost::Gift(P1));
    }
    resolve_top(&cast(&s, P0, &PERCH_PROTECTION, vec![], payment))
}

/// Perch Protection: "Create four 2/2 blue Bird creature tokens with flying.
/// ... Exile Perch Protection." Without the gift nothing else happens.
#[test]
fn perch_protection_without_the_gift_makes_four_birds() {
    let s = perch(false);
    exiled(&s, &PERCH_PROTECTION);
    assert_eq!(named(&s, P0, "Bird Token"), 4);
    let bird = s.find_on_battlefield_named(P0, "Bird Token").unwrap();
    assert_eq!(pt(&s, bird), (2, 2));
    assert!(s.has_keyword(bird, Keyword::Flying));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let healed = play(&s, P0, &TONIC, vec![]);
    assert_eq!(healed.player(P0).life, 23);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0, "no extra turn");
}

/// "If the gift was promised, all permanents you control phase out, and
/// until your next turn, your life total can't change and you gain
/// protection from everything."
#[test]
fn perch_protection_with_the_gift_hides_you_until_your_next_turn() {
    let s = perch(true);
    exiled(&s, &PERCH_PROTECTION);
    assert!(s.permanents_controlled_by(P0).is_empty(), "the Birds too");
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let healed = play(&s, P0, &TONIC, vec![]);
    assert_eq!(healed.player(P0).life, 20);

    // The opponent's extra turn, then their own.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.turn.active_player, P1);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let bolt = |s: &GameState| {
        let id = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        cast_from(
            s,
            P1,
            id,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        )
    };
    assert!(bolt(&s).is_err(), "protection from everything");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P1, &[giant], P0);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(s.turn.active_player, P1, "the turn after the extra one");
    assert_eq!(s.player(P0).life, 20);
    assert!(bolt(&s).is_err());

    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Upkeep);
    assert_eq!(s.turn.active_player, P0);
    assert_eq!(named(&s, P0, "Bird Token"), 4);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&bolt(&s).unwrap());
    assert_eq!(s.player(P0).life, 17);
}

/// Steelburr Champion: "Offspring {1}{W}": a 1/1 token copy.
#[test]
fn steelburr_champion_has_an_offspring() {
    let s = Scenario::new()
        .hand(P0, &[STEELBURR_CHAMPION])
        .mana(P0, ManaType::White, 5)
        .build();
    let mut paid = Payment::from_pool();
    paid.additional.push(AdditionalCost::Offspring(0));
    let with = resolve_stack(&cast(&s, P0, &STEELBURR_CHAMPION, vec![], paid));
    assert_eq!(named(&with, P0, "Steelburr Champion"), 2);
    let without = resolve_stack(&cast(
        &s,
        P0,
        &STEELBURR_CHAMPION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(named(&without, P0, "Steelburr Champion"), 1);
}

/// "Whenever an opponent casts a noncreature spell, put a +1/+1 counter on
/// this creature."
#[test]
fn steelburr_champion_grows_with_opposing_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P1, &[STEELBURR_CHAMPION])
        .hand(P0, &[SOL_RING, BEAR_CUB])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let champion = bf(&s, P1, &STEELBURR_CHAMPION);
    assert!(s.has_keyword(champion, Keyword::Vigilance));
    let ring = cast(&s, P0, &SOL_RING, vec![], Payment::from_pool());
    // It resolves before the spell.
    let ring = resolve_top(&ring);
    assert_eq!(plus_counters(&ring, champion), 1);
    assert_eq!(ring.stack.len(), 1);
    let cub = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(cub.stack.len(), 1, "a creature spell");
    let own = act(&s, GameAction::pass(P0));
    let own = cast(
        &own,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(own.stack.len(), 1, "not an opponent's");
}

/// Tempt with Bunnies: "Draw a card and create a 1/1 white Rabbit creature
/// token. Then each opponent may draw a card and create a 1/1 white Rabbit
/// creature token. For each opponent who does, you draw a card and you
/// create a 1/1 white Rabbit creature token."
#[test]
fn tempt_with_bunnies_offers_the_opponent_a_rabbit() {
    let s = Scenario::new()
        .hand(P0, &[TEMPT_WITH_BUNNIES])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = play(&s, P0, &TEMPT_WITH_BUNNIES, vec![]);
    let state =
        |s: &GameState| [P0, P1].map(|p| (s.player(p).hand.len(), named(s, p, "Rabbit Token")));
    assert_eq!(state(&s), [(1, 1), (0, 0)]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    assert_eq!(state(&option(&s, P1, 1)), [(2, 2), (1, 1)]);
    assert_eq!(state(&option(&s, P1, 0)), [(1, 1), (0, 0)]);
}

/// Cast on the opponent's turn, the gift is a second turn for them, and the
/// protection lasts through both.
#[test]
fn perch_protection_on_the_opponents_turn_lasts_through_the_extra_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .turn(2)
        .hand(P0, &[PERCH_PROTECTION])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[MOUNTAIN])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .mana(P0, ManaType::White, 6)
        .build();
    let mut payment = Payment::from_pool();
    payment.additional.push(AdditionalCost::Gift(P1));
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(&s, P0, &PERCH_PROTECTION, vec![], payment));
    let bolt = |s: &GameState| {
        let id = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
        let mountain = bf(s, P1, &MOUNTAIN);
        cast_from(
            s,
            P1,
            id,
            vec![Target::Player(P0)],
            Payment::tap(&[mountain]),
        )
    };
    let extra = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    assert_eq!(extra.turn.active_player, P1);
    assert!(extra.permanents_controlled_by(P0).is_empty());
    assert!(bolt(&extra).is_err());
    let mine = advance_until(&extra, |s| {
        s.turn.number == 4 && s.turn.step == Step::Upkeep
    });
    assert_eq!(mine.turn.active_player, P0);
    assert_eq!(mine.permanents_controlled_by(P0).len(), 5);
    assert!(bolt(&act(&mine, GameAction::pass(P0))).is_ok());
}
