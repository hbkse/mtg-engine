//! Behaviour tests for the green Arabian Nights (ARN) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn cyclone_grows_and_burns_everyone_while_paid_for() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[CYCLONE, FOREST, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .counters(P0, &CYCLONE, CounterKind::Named("wind".into()), 1),
        P0,
    );
    let asked = resolve_top(&s);
    let forests: Vec<ObjectId> = asked
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
        .map(|o| o.id)
        .collect();
    let paid = pay(&asked, P0, Some(Payment::tap(&forests)));
    assert_eq!((paid.player(P0).life, paid.player(P1).life), (18, 18));
    assert!(paid.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(paid.find_on_battlefield(P0, &CYCLONE).is_some());
    let declined = pay(&asked, P0, None);
    assert_eq!(declined.player(P1).life, 20);
    assert!(declined.find_on_battlefield(P0, &CYCLONE).is_none());
}

#[test]
fn drop_of_honey_destroys_the_weakest_then_goes() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[DROP_OF_HONEY, HILL_GIANT])
            .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS]),
        P0,
    );
    let s = resolve_top(&s);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    let s = Scenario::new().battlefield(P0, &[DROP_OF_HONEY]).build();
    let s = resolve_stack(&act(&s, GameAction::pass(P0)));
    assert!(s.find_on_battlefield(P0, &DROP_OF_HONEY).is_none());
}

#[test]
fn metamorphosis_mana_is_for_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[METAMORPHOSIS, GRIZZLY_BEARS, DIVINATION])
        .battlefield(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bf(&s, P0, &HILL_GIANT))],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &METAMORPHOSIS, vec![], payment));
    let blue = option(&s, P0, 1);
    assert_eq!(blue.player(P0).mana_pool.get(ManaType::Blue), 5);
    assert!(try_cast(&blue, P0, &DIVINATION, vec![], Payment::from_pool()).is_err());
    let green = option(&s, P0, 4);
    assert!(try_cast(&green, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}
