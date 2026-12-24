//! Behaviour tests for the blue Arabian Nights (ARN) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// "For as long as this creature remains tapped and that creature's power
/// remains less than or equal to this creature's power."
#[test]
fn old_man_of_the_sea_loses_a_creature_that_outgrows_it() {
    let s = Scenario::new()
        .hand(P0, &[GIANT_GROWTH])
        .battlefield(P0, &[OLD_MAN_OF_THE_SEA])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Green, 1)
        .build();
    let man = bf(&s, P0, &OLD_MAN_OF_THE_SEA);
    let i = ability_index(&s, man, "Gain control");
    let giant = Target::Object(bf(&s, P1, &HILL_GIANT));
    assert!(activate(&s, P0, man, i, vec![giant], Payment::default()).is_err());
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P0,
        &OLD_MAN_OF_THE_SEA,
        "Gain control",
        vec![Target::Object(bears)],
    )
    .unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.object(bears).unwrap().controller, P0);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    assert_eq!(resolve_top(&s).object(bears).unwrap().controller, P1);
}

#[test]
fn serendib_djinn_burns_its_controller_for_an_island() {
    for (land, life) in [(ISLAND, 17), (FOREST, 20)] {
        let s = at_upkeep_of(
            Scenario::new().battlefield(P0, &[SERENDIB_DJINN, ISLAND, FOREST]),
            P0,
        );
        let s = resolve_top(&s);
        let s = choose(&s, P0, vec![bf(&s, P0, &land)]);
        assert_eq!(s.player(P0).life, life);
        assert!(s.find_on_battlefield(P0, &land).is_none());
    }
    // The last land: the Djinn goes too.
    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[SERENDIB_DJINN, FOREST]),
        P0,
    );
    assert!(
        resolve_stack(&s)
            .find_on_battlefield(P0, &SERENDIB_DJINN)
            .is_none()
    );
}

#[test]
fn merchant_ship_needs_islands_on_both_sides() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MERCHANT_SHIP, ISLAND])
        .battlefield(P1, &[ISLAND]);
    let s = s.build();
    let ship = bf(&s, P0, &MERCHANT_SHIP);
    let s = to_declare_blockers(&attack(&s, P0, &[ship], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    assert_eq!(resolve_top(&s).player(P0).life, 22);
    let s = Scenario::new()
        .battlefield(P0, &[MERCHANT_SHIP, FOREST])
        .build();
    let s = resolve_stack(&act(&s, GameAction::pass(P0)));
    assert!(s.find_on_battlefield(P0, &MERCHANT_SHIP).is_none());
}
