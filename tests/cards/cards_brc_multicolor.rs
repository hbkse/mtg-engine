//! Behaviour tests for the multicolor cards of The Brothers' War Commander (BRC),
//! each checked against its Oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::cards::{token, token_ids};
use mtg_engine::*;

#[test]
fn mishra_copies_a_noncreature_artifact_as_a_warform_for_the_turn() {
    let s = Scenario::new()
        .turn(2)
        .battlefield(P0, &[MISHRA_EMINENT_ONE, SOL_RING, ORNITHOPTER])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let ring = bf(&s, P0, &SOL_RING);
    let thopter = bf(&s, P0, &ORNITHOPTER);
    let s = advance_until(&s, |s| s.pending.is_some());
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let creature = GameAction::ChooseTargets {
        player: P0,
        targets: vec![Target::Object(thopter)],
    };
    assert!(apply(&s, creature, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(ring)]));
    let warform = s
        .find_on_battlefield_named(P0, "Mishra's Warform")
        .expect("the Warform");
    assert_eq!(pt(&s, warform), (4, 4));
    let is = s.characteristics(warform).unwrap();
    assert!(is.has_subtype("Construct"));
    assert!(is.types.contains(&CardType::Artifact) && s.is_creature(warform));
    assert_eq!(s.abilities_of(warform).len(), 2, "Sol Ring's, and haste");
    let s = to_declare_attackers(&s);
    let s = attack(&s, P0, &[warform], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 16);
    let s = through_end_step(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Mishra's Warform")
            .is_none()
    );
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

fn count(s: &GameState, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == P0 && o.card.is_token && o.card.name == name)
        .count()
}

#[test]
fn tawnos_copies_up_to_one_artifact_token_and_mills() {
    let s = Scenario::new()
        .battlefield(P0, &[TAWNOS_SOLEMN_SURVIVOR, SOL_RING])
        .permanent(P0, token(&token_ids::TREASURE).unwrap())
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let treasure = s.find_on_battlefield_named(P0, "Treasure Token").unwrap();
    let copy = |targets| use_ability(&s, P0, &TAWNOS_SOLEMN_SURVIVOR, "Mill two", targets);
    assert!(copy(vec![Target::Object(bf(&s, P0, &SOL_RING))]).is_err());
    let one = resolve_top(&copy(vec![Target::Object(treasure)]).unwrap());
    assert_eq!(count(&one, "Treasure Token"), 2);
    assert_eq!(one.player(P0).graveyard.len(), 2);
    let none = resolve_top(&copy(vec![]).unwrap());
    assert_eq!(count(&none, "Treasure Token"), 1);
    assert_eq!(none.player(P0).graveyard.len(), 2, "mills all the same");
}

#[test]
fn tawnos_makes_an_artifact_copy_of_the_exiled_card() {
    let s = pool_for(
        Scenario::new()
            .battlefield(P0, &[TAWNOS_SOLEMN_SURVIVOR])
            .permanent(P0, token(&token_ids::TREASURE).unwrap())
            .permanent(P0, token(&token_ids::TREASURE).unwrap())
            .graveyard(P0, &[SERRA_ANGEL, FOREST]),
        P0,
        "{1}{W}{U}{B}",
    )
    .build();
    let tawnos = bf(&s, P0, &TAWNOS_SOLEMN_SURVIVOR);
    let i = ability_index(&s, tawnos, "Sacrifice two");
    let pay = |card: &OracleId, treasures: usize| {
        let mut additional: Vec<AdditionalCost> = s
            .permanents()
            .filter(|o| o.card.is_token)
            .take(treasures)
            .map(|o| AdditionalCost::Sacrifice(o.id))
            .collect();
        additional.push(AdditionalCost::Exile(
            s.find_in_graveyard(P0, card).unwrap(),
        ));
        let paid = Payment {
            additional,
            ..Payment::from_pool()
        };
        activate(&s, P0, tawnos, i, vec![], paid)
    };
    assert!(pay(&FOREST, 2).is_err());
    assert!(pay(&SERRA_ANGEL, 1).is_err());
    let s = pay(&SERRA_ANGEL, 2).unwrap();
    assert_eq!(count(&s, "Treasure Token"), 0);
    let s = resolve_top(&s);
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let types = s.characteristics(angel).unwrap().types.clone();
    assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Creature));
    assert!(s.object(angel).unwrap().card.is_token);
    assert_eq!(pt(&s, angel), (4, 4));
}

#[test]
fn the_archimandrite_gains_life_by_the_hand_and_pumps_its_people() {
    let upkeep = |hand: &[OracleId]| {
        at_upkeep_of(
            Scenario::new().hand(P0, hand).battlefield(
                P0,
                &[THE_ARCHIMANDRITE, TAWNOS_SOLEMN_SURVIVOR, GRIZZLY_BEARS],
            ),
            P0,
        )
    };
    let few = resolve_stack(&upkeep(&[FOREST; 2]));
    assert_eq!(few.player(P0).life, 20, "no negative life");
    let s = resolve_stack(&upkeep(&[FOREST; 6]));
    assert_eq!(s.player(P0).life, 22);
    let (monk, tawnos) = (
        bf(&s, P0, &THE_ARCHIMANDRITE),
        bf(&s, P0, &TAWNOS_SOLEMN_SURVIVOR),
    );
    assert_eq!(pt(&s, monk), (2, 5));
    assert_eq!(pt(&s, tawnos), (3, 3));
    assert!(s.has_keyword(tawnos, Keyword::Vigilance));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(pt(&s, bears), (2, 2));
}

#[test]
fn the_archimandrite_taps_three_even_the_new_ones_to_draw() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THE_ARCHIMANDRITE, TAWNOS_SOLEMN_SURVIVOR, GRIZZLY_BEARS],
        )
        .hand(P0, &[WRECK_HUNTER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &WRECK_HUNTER, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P0)]));
    let monk = bf(&s, P0, &THE_ARCHIMANDRITE);
    let tawnos = bf(&s, P0, &TAWNOS_SOLEMN_SURVIVOR);
    let hunter = bf(&s, P0, &WRECK_HUNTER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, monk, "Draw a card");
    let draw = |who: &[ObjectId]| activate(&s, P0, monk, i, vec![], tapping(who));
    assert!(draw(&[monk, tawnos]).is_err());
    assert!(draw(&[monk, tawnos, bears]).is_err());
    let s = resolve_top(&draw(&[monk, tawnos, hunter]).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn urza_costs_less_by_artifact_creatures_and_builds_constructs() {
    let s = Scenario::new()
        .hand(P0, &[URZA_CHIEF_ARTIFICER])
        .battlefield(P0, &[ORNITHOPTER, MEMNITE, SOL_RING])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 2)
        .build();
    // {3} less two artifact creatures; Sol Ring doesn't count.
    let s = cast(&s, P0, &URZA_CHIEF_ARTIFICER, vec![], Payment::from_pool());
    assert!(s.player(P0).mana_pool.units.is_empty());
    let s = resolve_top(&s);
    assert!(s.has_keyword(bf(&s, P0, &MEMNITE), Keyword::Menace));
    assert!(!s.has_keyword(bf(&s, P0, &URZA_CHIEF_ARTIFICER), Keyword::Menace));
    let s = through_end_step(&s);
    let construct = s.find_on_battlefield_named(P0, "Construct Token").unwrap();
    assert_eq!(pt(&s, construct), (4, 4), "it counts itself");
    assert!(s.has_keyword(construct, Keyword::Menace));
}

/// Ashnod the Uncaring: an ability that sacrificed something is copied, one
/// that didn't isn't.
#[test]
fn ashnod_copies_abilities_paid_with_sacrifices() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHNOD_THE_UNCARING, VISCERA_SEER, GRIZZLY_BEARS])
        .battlefield(P0, &[PRODIGAL_PYROMANCER])
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let seer = bf(&s, P0, &VISCERA_SEER);
    let i = ability_index(&s, seer, "Scry");
    let s2 = activate(&s, P0, seer, i, vec![], sacrificing(bears)).unwrap();
    assert_eq!(s2.stack.len(), 2);
    assert_eq!(option(&resolve_top(&s2), P0, 1).stack.len(), 2, "copied");
    assert_eq!(option(&resolve_top(&s2), P0, 0).stack.len(), 1);
    let face = vec![Target::Player(P1)];
    let pinged = use_ability(&s, P0, &PRODIGAL_PYROMANCER, "damage", face).unwrap();
    assert_eq!(pinged.stack.len(), 1);
}
