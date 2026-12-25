//! Behaviour tests for the multicolour cards of Secret Lair Countdown (SLC):
//! each test puts the card in a position and checks it does what its oracle
//! text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// He draws only once you've cast a noncreature spell this turn: not a
/// creature spell, nor an opponent's.
#[test]
fn doctor_strange_draws_after_your_noncreature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[DOCTOR_STRANGE_MASTER_OF_MAGIC])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .build();
    let strange = s
        .find_on_battlefield(P0, &DOCTOR_STRANGE_MASTER_OF_MAGIC)
        .unwrap();
    let abilities = s.ability_list(strange);
    let activated = |a: &Ability| matches!(a, Ability::Activated(_));
    let index = abilities.iter().position(activated).unwrap();
    let draw = |s: &GameState| activate(s, P0, strange, index, vec![], Payment::default());
    let pass = |s: &GameState, player| {
        apply(s, GameAction::PassPriority { player }, &ApplyFlags::NONE).unwrap()
    };
    let bolt = |s: &GameState, by: PlayerId, at: PlayerId| {
        let bolted = vec![Target::Player(at)];
        cast(s, by, &LIGHTNING_BOLT, bolted, Payment::from_pool())
    };
    assert!(draw(&s).is_err(), "no spell yet");
    let theirs = bolt(&pass(&s, P0), P1, P0);
    assert!(draw(&pass(&theirs, P1)).is_err(), "an opponent's spell");

    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(draw(&s).is_err(), "a creature spell");
    assert_eq!(s.power(strange), Some(2));
    let s = bolt(&resolve_top(&s), P0, P1);
    // The spell needn't have resolved. (Prowess is above it.)
    let hand = s.player(P0).hand.len();
    let s = draw(&s).expect("a noncreature spell was cast");
    assert!(s.object(strange).unwrap().tapped);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = resolve_top(&s);
    assert_eq!((s.power(strange), s.toughness(strange)), (Some(3), Some(4)));
}

/// The counters go on him and on the God, or on him alone, the first time
/// each turn only. An indestructible enchantment that isn't a creature for
/// now is no God (205.1b).
#[test]
fn beta_ray_bill_shares_a_counter_with_a_god() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[BETA_RAY_BILL, HAZORET_THE_FERVENT, EREBOS_BLEAK_HEARTED],
        )
        .battlefield(P1, &[HAZORET_THE_FERVENT])
        .hand(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let on = |p, card: &OracleId| s.find_on_battlefield(p, card).unwrap();
    let (bill, god) = (on(P0, &BETA_RAY_BILL), on(P0, &HAZORET_THE_FERVENT));
    let grow = |s: &GameState| {
        let him = vec![Target::Object(bill)];
        cast(s, P0, &GIANT_GROWTH, him, Payment::from_pool())
    };
    let targeted = grow(&s);
    let choose = |targets: Vec<ObjectId>| {
        let targets = targets.into_iter().map(Target::Object).collect();
        let answer = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        apply(&targeted, answer, &ApplyFlags::NONE)
    };
    let erebos = on(P0, &EREBOS_BLEAK_HEARTED);
    assert!(choose(vec![erebos]).is_err(), "not a God");
    assert!(choose(vec![on(P1, &HAZORET_THE_FERVENT)]).is_err());

    let alone = resolve_top(&choose(vec![]).unwrap());
    assert_eq!((counters(&alone, bill), counters(&alone, god)), (1, 0));

    let both = resolve_top(&choose(vec![god]).unwrap());
    assert_eq!((counters(&both, bill), counters(&both, god)), (1, 1));
    // The second time in the turn does nothing.
    let again = grow(&resolve_top(&both));
    assert!(again.pending.is_none());
    let again = resolve_top(&again);
    assert_eq!((counters(&again, bill), counters(&again, god)), (1, 1));
}
