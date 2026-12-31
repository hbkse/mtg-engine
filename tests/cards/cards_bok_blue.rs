//! Behaviour tests for the blue Betrayers of Kamigawa (BOK) cards: each test puts the
//! card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn minamos_meddling_discards_the_cards_spliced_onto_the_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[EVERMIND, EVERMIND, GLACIAL_RAY, GLACIAL_RAY, FOREST])
        .mana(P1, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 2)
        .hand(P0, &[MINAMOS_MEDDLING, EVERMIND])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Splice(
            s.find_in_hand(P1, &EVERMIND).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = cast(&s, P1, &GLACIAL_RAY, vec![Target::Player(P0)], payment);
    let ray = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &MINAMOS_MEDDLING,
        vec![Target::Object(ray)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty());
    // Both Everminds, spliced or not; the other Glacial Ray stays.
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &EVERMIND).is_none());
    assert!(s.find_in_hand(P0, &EVERMIND).is_some());
    assert_eq!(s.player(P0).life, 20);
}

#[test]
fn patron_of_the_moon_puts_up_to_two_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[PATRON_OF_THE_MOON])
        .hand(P0, &[FOREST, ISLAND, SWAMP, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let patron = s.find_on_battlefield(P0, &PATRON_OF_THE_MOON).unwrap();
    assert!(s.has_keyword(patron, Keyword::Flying));
    let i = ability_index(&s, patron, "two land cards");
    let s = resolve_top(&activate(&s, P0, patron, i, vec![], Payment::from_pool()).unwrap());
    let lands: Vec<ObjectId> = [FOREST, SWAMP]
        .iter()
        .map(|l| s.find_in_hand(P0, l).unwrap())
        .collect();
    assert!(choose(&s, P0, vec![]).player(P0).hand.len() == 4);
    let s = choose(&s, P0, lands);
    for land in [FOREST, SWAMP] {
        let land = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(land).unwrap().tapped);
    }
}

#[test]
fn minamos_meddling_discards_even_if_the_spell_cant_be_countered() {
    let spell = CardDefinition::instant(OracleId::new("test-unc"), "Unc", "{U}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .active_player(P1)
        .card_in_hand(P1, spell)
        .hand(P1, &[EVERMIND, EVERMIND, FOREST])
        .library(P1, &[FOREST])
        .mana(P1, ManaType::Blue, 3)
        .hand(P0, &[MINAMOS_MEDDLING])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let payment = Payment {
        additional: vec![AdditionalCost::Splice(
            s.find_in_hand(P1, &EVERMIND).unwrap(),
        )],
        ..Payment::from_pool()
    };
    let s = cast(&s, P1, &OracleId::new("test-unc"), vec![], payment);
    let u = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast(
        &s,
        P0,
        &MINAMOS_MEDDLING,
        vec![Target::Object(u)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    let s = resolve_top(&s);
    assert_eq!((s.player(P1).life, s.player(P1).hand.len()), (21, 2));
}

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Jetting Glasskite counters the first spell to target it each turn, not
/// the second.
#[test]
fn jetting_glasskite_counters_the_first_each_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[JETTING_GLASSKITE])
        .hand(P0, &[SHOCK, MURDER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 3)
        .build();
    let kite = on(&s, P1, &JETTING_GLASSKITE);
    let s = resolve_stack(&go(&s, P0, &SHOCK, vec![Target::Object(kite)]));
    assert_eq!(s.object(kite).unwrap().damage, 0);
    let s = resolve_stack(&go(&s, P0, &MURDER, vec![Target::Object(kite)]));
    assert!(s.find_on_battlefield(P1, &JETTING_GLASSKITE).is_none());
}

/// Kaijin of the Vanishing Touch sends back the creature it blocked.
#[test]
fn kaijin_returns_the_creature_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[KAIJIN_OF_THE_VANISHING_TOUCH])
        .build();
    let bears = on(&s, P0, &GRIZZLY_BEARS);
    let kaijin = on(&s, P1, &KAIJIN_OF_THE_VANISHING_TOUCH);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = resolve_top(&block(&s, P1, kaijin, bears));
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(
        s.find_on_battlefield(P1, &KAIJIN_OF_THE_VANISHING_TOUCH)
            .is_some()
    );
}

/// Threads of Disloyalty falls off a creature whose mana value it no longer
/// allows, and never enchants a bigger one.
#[test]
fn threads_of_disloyalty_takes_only_small_creatures() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[THREADS_OF_DISLOYALTY])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    assert!(
        try_cast(
            &s,
            P0,
            &THREADS_OF_DISLOYALTY,
            vec![giant],
            Payment::from_pool()
        )
        .is_err()
    );
    let bears = Target::Object(on(&s, P1, &GRIZZLY_BEARS));
    let s = resolve_top(&go(&s, P0, &THREADS_OF_DISLOYALTY, vec![bears]));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Genju of the Falls returns to its owner's hand from the graveyard it was
/// put into with nothing left to enchant (400.7f), if they want it.
#[test]
fn genju_returns_as_its_land_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[GENJU_OF_THE_FALLS, STONE_RAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 3)
        .build();
    let island = Target::Object(on(&s, P0, &ISLAND));
    let s = resolve_top(&go(&s, P0, &GENJU_OF_THE_FALLS, vec![island]));
    let s = resolve_top(&go(&s, P0, &STONE_RAIN, vec![island]));
    assert!(s.find_in_graveyard(P0, &GENJU_OF_THE_FALLS).is_some());
    let s = resolve_top(&s);
    let no = option(&s, P0, 0);
    assert!(no.find_in_graveyard(P0, &GENJU_OF_THE_FALLS).is_some());
    let yes = option(&s, P0, 1);
    assert!(yes.find_in_hand(P0, &GENJU_OF_THE_FALLS).is_some());
}
