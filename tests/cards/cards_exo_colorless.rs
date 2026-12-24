//! Exodus (EXO): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn licid_on(s: &GameState, licid: &OracleId, host: ObjectId) -> GameState {
    let id = s.find_on_battlefield(P0, licid).unwrap();
    resolve_top(
        &activate(
            s,
            P0,
            id,
            0,
            vec![Target::Object(host)],
            Payment::from_pool(),
        )
        .unwrap(),
    )
}

fn end_it(s: &GameState) -> GameState {
    let index = queries::special_actions(s, P0)[0].index;
    act(
        s,
        GameAction::TakeSpecialAction {
            player: P0,
            index,
            payment: Payment::from_pool(),
        },
    )
}

#[test]
fn transmogrifying_licid_stops_being_an_artifact_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[TRANSMOGRIFYING_LICID, BEAR_CUB])
        .mana(P0, ManaType::White, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let id = s.find_on_battlefield(P0, &TRANSMOGRIFYING_LICID).unwrap();
    let s = licid_on(&s, &TRANSMOGRIFYING_LICID, bear);
    let c = s.characteristics(id).unwrap();
    assert_eq!(
        (c.types, c.subtypes),
        (vec![CardType::Enchantment], vec!["Aura".to_string()])
    );
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(3), Some(3)));
    assert!(
        s.characteristics(bear)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    let s = end_it(&s);
    let c = s.characteristics(id).unwrap();
    assert!(
        c.has_type(CardType::Artifact) && c.is_creature() && !c.has_type(CardType::Enchantment)
    );
    assert_eq!(s.power(bear), Some(2));
}

/// City of Traitors: another land you play makes you sacrifice it, itself
/// being played or an opponent's land doesn't.
#[test]
fn city_of_traitors_goes_when_you_play_another_land() {
    let s = Scenario::new().hand(P0, &[CITY_OF_TRAITORS]).build();
    let s = play_land(&s, P0, &CITY_OF_TRAITORS);
    assert!(s.stack.is_empty());
    let s = Scenario::new()
        .battlefield(P0, &[CITY_OF_TRAITORS])
        .hand(P0, &[FOREST])
        .build();
    let s = resolve_stack(&play_land(&s, P0, &FOREST));
    assert!(s.find_on_battlefield(P0, &CITY_OF_TRAITORS).is_none());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CITY_OF_TRAITORS])
        .hand(P1, &[FOREST])
        .build();
    assert!(play_land(&s, P1, &FOREST).stack.is_empty());
}

/// Memory Crystal: an opponent's buyback costs {2} less too.
#[test]
fn memory_crystal_makes_buyback_cheaper() {
    let s = Scenario::new()
        .battlefield(P1, &[MEMORY_CRYSTAL])
        .hand(P0, &[LAB_RATS])
        .mana(P0, ManaType::Black, 3)
        .build();
    let mut payment = Payment::from_pool();
    payment.additional = vec![AdditionalCost::Buyback];
    let s = resolve_top(&cast(&s, P0, &LAB_RATS, vec![], payment));
    assert!(s.find_in_hand(P0, &LAB_RATS).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Thopter Squadron: a counter for a Thopter, a Thopter for a counter, and
/// never itself.
#[test]
fn thopter_squadron_splits_and_joins() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[THOPTER_SQUADRON])
        .counters(P0, &THOPTER_SQUADRON, CounterKind::PlusOnePlusOne, 3)
        .build();
    let it = s.battlefield[0];
    let make = ability_index(&s, it, "Create a 1/1");
    let eat = ability_index(&s, it, "Sacrifice another Thopter");
    let join = |s: &GameState, food| {
        let payment = Payment {
            additional: vec![AdditionalCost::Sacrifice(food)],
            ..Payment::from_pool()
        };
        activate(s, P0, it, eat, vec![], payment)
    };
    assert!(join(&s, it).is_err());
    let s = resolve_top(&activate(&s, P0, it, make, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(it), s.battlefield.len()), (Some(2), 2));
    let s = resolve_top(&join(&s, s.battlefield[1]).unwrap());
    assert_eq!((s.power(it), s.battlefield.len()), (Some(3), 1));
}

/// Null Brooch: works with an empty hand, and not on creature spells.
#[test]
fn null_brooch_counters_noncreature_spells() {
    let s = plenty(plenty(Scenario::new().active_player(P1), P0), P1)
        .battlefield(P0, &[NULL_BROOCH])
        .hand(P1, &[SHOCK, HILL_GIANT])
        .build();
    let brooch = s.battlefield[0];
    let counter = |c: &OracleId, on| {
        let s = act(
            &cast(&s, P1, c, on, Payment::from_pool()),
            GameAction::pass(P1),
        );
        let spell = vec![Target::Object(s.stack[0].source_object())];
        activate(&s, P0, brooch, 0, spell, Payment::from_pool())
    };
    assert!(counter(&HILL_GIANT, vec![]).is_err());
    let s = resolve_top(&counter(&SHOCK, vec![Target::Player(P0)]).unwrap());
    assert!(s.stack.is_empty());
}
