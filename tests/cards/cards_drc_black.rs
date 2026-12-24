//! Aetherdrift Commander (DRC) black cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Lost Monarch of Ifnir: it and your other Zombies have afflict 3.
#[test]
fn lost_monarch_of_ifnir_shares_afflict() {
    let s = Scenario::new()
        .battlefield(P0, &[LOST_MONARCH_OF_IFNIR, WALKING_CORPSE, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SERRA_ANGEL, SERRA_ANGEL])
        .step(Step::DeclareAttackers)
        .build();
    let monarch = bf(&s, P0, &LOST_MONARCH_OF_IFNIR);
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angels: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = to_declare_blockers(&attack(&s, P0, &[monarch, corpse, bears], P1));
    let blocks = [monarch, corpse, bears]
        .into_iter()
        .zip(angels)
        .map(|(attacker, blocker)| BlockDeclaration { blocker, attacker })
        .collect();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    assert_eq!(s.stack.len(), 2, "the Bears don't have it");
    assert_eq!(resolve_stack(&s).player(P1).life, 14);
}

fn after_combat(attacker: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[LOST_MONARCH_OF_IFNIR, attacker.clone()])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SHOCK])
        .build();
    let id = bf(&s, P0, &attacker);
    let s = hit_unblocked(&s, id);
    advance_until(&s, |s| s.turn.step == Step::PostcombatMain)
}

/// Lost Monarch of Ifnir: at your second main phase, after a Zombie dealt
/// combat damage to a player, mill three, then you may return a creature.
#[test]
fn lost_monarch_of_ifnir_mills_and_returns_after_a_zombie_connects() {
    let s = after_combat(WALKING_CORPSE);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let back = choose(&s, P0, vec![bears]);
    assert!(back.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let none = choose(&s, P0, vec![]);
    assert_eq!(none.player(P0).graveyard.len(), 3);

    // Only the second main phase, not a third (rule 505.1b).
    let s = Scenario::new()
        .hand(P0, &[RELENTLESS_ASSAULT])
        .mana(P0, ManaType::Red, 4)
        .add_to(&none);
    let s = play(&s, P0, &RELENTLESS_ASSAULT, vec![]);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.stack.is_empty());

    let s = after_combat(GRIZZLY_BEARS);
    assert!(s.stack.is_empty(), "no Zombie dealt it");
}

/// Lost Monarch of Ifnir: a Zombie that dealt the damage and then died still
/// counts.
#[test]
fn lost_monarch_of_ifnir_remembers_a_dead_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[LOST_MONARCH_OF_IFNIR, WALKING_CORPSE, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST, GRIZZLY_BEARS, SHOCK])
        .build();
    let corpse = bf(&s, P0, &WALKING_CORPSE);
    let s = hit_unblocked(&s, corpse);
    let mana = Payment::tap(&[bf(&s, P0, &MOUNTAIN)]);
    let s = cast(&s, P0, &SHOCK, vec![Target::Object(corpse)], mana);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &WALKING_CORPSE).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.stack.len(), 1);
}
