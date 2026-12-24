//! Stronghold (STH): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Hidden Retreat: a card from your hand on top of your library, and that
/// spell deals no damage this turn.
#[test]
fn hidden_retreat_stops_a_spells_damage() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .battlefield(P0, &[HIDDEN_RETREAT])
        .hand(P0, &[FOREST])
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let spell = Target::Object(s.stack[0].source_object());
    let retreat = s.battlefield[0];
    let forest = s.player(P0).hand[0];
    let payment = Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(forest)],
        ..Payment::default()
    };
    assert!(activate(&s, P0, retreat, 0, vec![spell], Payment::default()).is_err());
    let s = resolve_stack(&activate(&s, P0, retreat, 0, vec![spell], payment).unwrap());
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Pursuit of Knowledge: a study counter instead of a draw, if you like;
/// three of them and it draw seven.
#[test]
fn pursuit_of_knowledge_stores_draws() {
    let study = || CounterKind::Named("study".into());
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[PURSUIT_OF_KNOWLEDGE])
        .counters(P0, &PURSUIT_OF_KNOWLEDGE, study(), 2)
        .unknown_library(P0, 9)
        .build();
    let it = s.battlefield[0];
    let s = advance_until(&s, |s| s.pending.is_some());
    let drawn = option(&s, P0, 0);
    assert_eq!(drawn.player(P0).hand.len(), 1);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    let i = ability_index(&s, it, "Draw seven");
    let act_on = |s: &GameState| activate(s, P0, it, i, vec![], Payment::default());
    assert!(act_on(&drawn).is_err());
    let s = act_on(&s).unwrap();
    assert!(s.object(it).is_none());
}

/// Temper: counters for the damage prevented, on the creature as the rest
/// is dealt.
#[test]
fn temper_turns_damage_into_counters() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[HILL_GIANT])
        .hand(P0, &[TEMPER, LIGHTNING_BOLT, SHOCK])
        .build();
    let giant = s.battlefield[0];
    let on = || vec![Target::Object(giant)];
    let s = resolve_top(&cast_x(&s, P0, &TEMPER, on(), 4, Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_BOLT, on(), Payment::from_pool()));
    assert_eq!(
        (s.power(giant), s.object(giant).unwrap().damage),
        (Some(6), 0)
    );
    let s = resolve_top(&cast(&s, P0, &SHOCK, on(), Payment::from_pool()));
    assert_eq!(
        (s.power(giant), s.object(giant).unwrap().damage),
        (Some(7), 1)
    );
}

/// Shaman en-Kor: damage from a source of your choice to a creature lands on
/// the Shaman; its first ability passes 1 damage on.
#[test]
fn shaman_en_kor_takes_the_damage() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SHAMAN_EN_KOR, LLANOWAR_ELVES, HILL_GIANT])
        .hand(P0, &[SHOCK])
        .build();
    let find = |c: &OracleId| s.find_on_battlefield(P0, c).unwrap();
    let (shaman, elves, giant) = (
        find(&SHAMAN_EN_KOR),
        find(&LLANOWAR_ELVES),
        find(&HILL_GIANT),
    );
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    );
    let shock = s.stack[0].source_object();
    let i = ability_index(&s, shaman, "source of your choice");
    let on = vec![Target::Object(elves)];
    let s = resolve_top(&activate(&s, P0, shaman, i, on, Payment::from_pool()).unwrap());
    let s = choose(&s, P0, vec![shock]);
    let i = ability_index(&s, shaman, "The next 1 damage");
    let on = vec![Target::Object(giant)];
    let s = resolve_top(&activate(&s, P0, shaman, i, on, Payment::default()).unwrap());
    let s = resolve_stack(&s);
    let damage = |id| s.object(id).unwrap().damage;
    assert_eq!((damage(elves), damage(shaman), damage(giant)), (0, 1, 1));
}
