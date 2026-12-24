//! Behaviour tests for the colorless Bloomburrow Commander (BLC) cards,
//! each checked against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn hamster() -> CardDefinition {
    cards::token(&cards::token_ids::HAMSTER).unwrap()
}

/// Rolling Hamsphere: +1/+1 for each Hamster you control, an opponent's
/// not counted; it isn't a creature until crewed.
#[test]
fn rolling_hamsphere_grows_with_your_hamsters() {
    let s = Scenario::new()
        .battlefield(P0, &[ROLLING_HAMSPHERE, HILL_GIANT, GRIZZLY_BEARS])
        .permanent(P0, hamster())
        .permanent(P1, hamster())
        .build();
    let sphere = bf(&s, P0, &ROLLING_HAMSPHERE);
    assert!(!s.is_creature(sphere));
    let i = ability_index(&s, sphere, "Crew");
    let crew = |who: &OracleId| {
        let who = bf(&s, P0, who);
        activate(&s, P0, sphere, i, vec![], tapping(&[who]))
    };
    assert!(crew(&GRIZZLY_BEARS).is_err(), "crew 3");
    let s = resolve_top(&crew(&HILL_GIANT).unwrap());
    assert!(s.is_creature(sphere));
    assert_eq!(pt(&s, sphere), (5, 5));
}

/// It attacks: three Hamsters first, then X counts them too.
#[test]
fn rolling_hamsphere_makes_hamsters_then_deals_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ROLLING_HAMSPHERE, HILL_GIANT])
        .permanent(P0, hamster())
        .build();
    let sphere = bf(&s, P0, &ROLLING_HAMSPHERE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, sphere, "Crew");
    let s = resolve_top(&activate(&s, P0, sphere, i, vec![], tapping(&[giant])).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[sphere], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    assert_eq!(pt(&s, sphere), (5, 5));
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 16, "four Hamsters");
    assert_eq!(pt(&s, sphere), (8, 8));
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 8);
}

/// Gone before the ability resolves, it still makes the Hamsters and deals
/// the damage (608.2h).
#[test]
fn rolling_hamsphere_gone_still_deals_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[ROLLING_HAMSPHERE, HILL_GIANT])
        .build();
    let sphere = bf(&s, P0, &ROLLING_HAMSPHERE);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, sphere, "Crew");
    let s = resolve_top(&activate(&s, P0, sphere, i, vec![], tapping(&[giant])).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[sphere], P1);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = Scenario::new()
        .hand(P0, &[MURDER])
        .mana(P0, ManaType::Black, 3)
        .add_to(&s);
    let s = cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(sphere)],
        Payment::from_pool(),
    );
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &ROLLING_HAMSPHERE).is_none());
    assert_eq!(s.player(P1).life, 17);
}

/// Sword of the Squeak: +1/+1 for each creature you control with base power
/// or toughness 1, once for a 1/1, bonuses not counted.
#[test]
fn sword_of_the_squeak_counts_small_creatures() {
    let sized = |id: &str, power, toughness| {
        CardDefinition::creature(OracleId::new(id), id, "{0}", &["Bear"], power, toughness)
    };
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SWORD_OF_THE_SQUEAK, P0, &GRIZZLY_BEARS)
        .permanent(P0, sized("blc-1-4", 1, 4))
        .permanent(P0, sized("blc-4-1", 4, 1))
        .permanent(P0, sized("blc-0-0", 0, 5))
        .permanent(P0, hamster())
        .permanent(P1, hamster())
        .build();
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (5, 5));
}

/// It may move to a Hamster, Mouse, Rat or Squirrel you control as that
/// enters.
#[test]
fn sword_of_the_squeak_may_jump_to_a_rodent() {
    let maker = |token| {
        CardDefinition::instant(OracleId::new("blc-maker"), "Maker", "{0}")
            .spell(vec![], Effect::create_tokens(token, 1))
    };
    let made = |token| {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &SWORD_OF_THE_SQUEAK, P0, &GRIZZLY_BEARS)
            .card_in_hand(P0, maker(token))
            .build();
        let card = s.find_in_hand_named(P0, "Maker").unwrap();
        resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = made(hamster());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let sword = bf(&s, P0, &SWORD_OF_THE_SQUEAK);
    let on = |s: &GameState| s.object(sword).unwrap().attached_to;
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let token = s.find_on_battlefield_named(P0, "Hamster Token").unwrap();
    assert_eq!(on(&option(&s, P0, 0)), Some(bears));
    let moved = option(&s, P0, 1);
    assert_eq!(on(&moved), Some(token));
    assert_eq!(pt(&moved, token), (2, 2));
    let fish = made(cards::token(&cards::token_ids::FISH_1_1_BLUE).unwrap());
    assert!(fish.stack.is_empty(), "not a Fish");
}
