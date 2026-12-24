//! Behaviour tests for the white Weatherlight (WTH) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P1's Bears under P0's Debt of Loyalty.
fn bears_in_debt(others: &[OracleId]) -> (GameState, ObjectId) {
    let mut hand = vec![DEBT_OF_LOYALTY];
    hand.extend_from_slice(others);
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &hand)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEBT_OF_LOYALTY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    (s, bears)
}

/// Debt of Loyalty: control changes only as the creature regenerates this
/// way, tapped, and lasts; unused, the shield is gone next turn.
#[test]
fn debt_of_loyalty_takes_what_it_saves() {
    let (s, bears) = bears_in_debt(&[SHOCK]);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    let saved = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let o = saved.object(bears).unwrap();
    assert!(o.controller == P0 && o.tapped);
    let later = advance_until(&saved, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    });
    assert_eq!(later.object(bears).unwrap().controller, P0);
    let unused = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(unused.continuous_effects.is_empty());
}

/// Debt of Loyalty's ruling (616.1): with another regeneration shield, one
/// is used and the other stays; which is offered as a choice.
#[test]
fn debt_of_loyalty_with_another_shield() {
    let (s, bears) = bears_in_debt(&[REGENERATE, SHOCK, SHOCK]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REGENERATE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    assert_eq!(
        s.continuous_effects
            .iter()
            .filter(|e| e.affected.contains(&bears))
            .count(),
        2,
        "one shield left, and the control change"
    );
    assert_eq!(s.replacement_choices.len(), 1);
}

/// Kithkin Armor: no blocker with power 3 or more; sacrificed, it stops the
/// chosen source's next damage to the creature it was on.
#[test]
fn kithkin_armor_guards_the_creature_it_left() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, WHITE_KNIGHT])
        .attached(P0, &KITHKIN_ARMOR, P0, &GRIZZLY_BEARS)
        .build();
    let find = |p, c: &OracleId| s.find_on_battlefield(p, c).unwrap();
    let (bears, armor) = (find(P0, &GRIZZLY_BEARS), find(P0, &KITHKIN_ARMOR));
    let (giant, knight) = (find(P1, &HILL_GIANT), find(P1, &WHITE_KNIGHT));
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    assert!(try_declare_blocks(&s, P1, &[(giant, bears)]).is_err());
    let s = block(&s, P1, knight, bears);
    let i = ability_index(&s, armor, "Sacrifice this Aura");
    let s = activate(&s, P0, armor, i, vec![], Payment::default()).unwrap();
    let s = choose(&resolve_top(&s), P0, vec![knight]);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Mistmoon Griffin: exiled as it dies, it returns the top creature card
/// left in the graveyard.
#[test]
fn mistmoon_griffin_returns_the_creature_below() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTMOON_GRIFFIN])
        .graveyard(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let it = s.find_on_battlefield(P0, &MISTMOON_GRIFFIN).unwrap();
    let s = resolve_stack(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(it)],
        Payment::from_pool(),
    ));
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
}

/// Abeyance: no instants, sorceries or abilities but mana abilities for the
/// target player this turn; creature spells are fine.
#[test]
fn abeyance_silences_a_player() {
    let s = pool_for(Scenario::new(), P1, "{1}{W}")
        .hand(P1, &[ABEYANCE])
        .battlefield(P0, &[MOUNTAIN, ICY_MANIPULATOR])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P1, 2)
        .build();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &ABEYANCE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 1);
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let icy = s.find_on_battlefield(P0, &ICY_MANIPULATOR).unwrap();
    assert!(activate(&s, P0, land, 0, vec![], Payment::default()).is_ok());
    let tap = activate(
        &s,
        P0,
        icy,
        0,
        vec![Target::Object(land)],
        Payment::from_pool(),
    );
    assert!(tap.is_err());
    let shock = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::tap(&[land]),
    );
    assert!(shock.is_err());
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_ok());
}

/// Volunteer Reserves: an age counter each upkeep, then {1} for each or
/// it's sacrificed.
#[test]
fn volunteer_reserves_are_paid_or_go() {
    let s = at_upkeep_of(
        Scenario::new().battlefield(P0, &[VOLUNTEER_RESERVES, PLAINS]),
        P0,
    );
    let asked = resolve_top(&s);
    let plains = bf(&asked, P0, &PLAINS);
    let paid = pay(&asked, P0, Some(Payment::tap(&[plains])));
    assert!(paid.find_on_battlefield(P0, &VOLUNTEER_RESERVES).is_some());
    let gone = pay(&asked, P0, None);
    assert!(gone.find_on_battlefield(P0, &VOLUNTEER_RESERVES).is_none());
}
