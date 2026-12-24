//! Exodus (EXO): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Oath of Druids: the player with fewer creatures reveals until a creature
/// card, which enters under their control; the rest go to the graveyard.
#[test]
fn oath_of_druids_finds_a_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P1, &[OATH_OF_DRUIDS, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SHOCK, SERRA_ANGEL, ISLAND])
        .build();
    let s = to_upkeep_trigger(&s);
    let s = match s.pending {
        Some(_) => choose_targets(&s, P0, vec![Target::Player(P1)]),
        None => s,
    };
    // The bears dying would leave it without a legal target.
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Crashing Boars: the defending player's choice of untapped creature must
/// block it, unless it's tapped by then.
#[test]
fn crashing_boars_makes_a_creature_of_their_choice_block() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CRASHING_BOARS])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .build();
    let (boars, giant, bears) = (s.battlefield[0], s.battlefield[1], s.battlefield[2]);
    let s = resolve_top(&attack(&s, P0, &[boars], P1));
    let s = to_declare_blockers(&choose(&s, P1, vec![giant]));
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, boars)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(giant, boars)]).is_ok());
}

/// Manabond: all your lands enter, and the rest of the hand is discarded.
#[test]
fn manabond_puts_all_lands_down() {
    let s = Scenario::new()
        .step(Step::PostcombatMain)
        .battlefield(P0, &[MANABOND])
        .hand(P0, &[FOREST, WASTELAND, SHOCK])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.battlefield.len(), 3);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 1);
}

/// Resuscitate: only the creatures you control as it resolves.
#[test]
fn resuscitate_reaches_the_creatures_you_have() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RESUSCITATE, HILL_GIANT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let s = resolve_top(&cast(&s, P0, &RESUSCITATE, vec![], Payment::from_pool()));
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let count = |i: usize| s.characteristics(s.battlefield[i]).unwrap().abilities.len();
    assert_eq!((count(0), count(1)), (1, 0));
}

/// Survival of the Fittest: a creature card for a creature card.
#[test]
fn survival_of_the_fittest_trades_creature_cards() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SURVIVAL_OF_THE_FITTEST])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .build();
    let discard = |c: &OracleId| {
        let payment = Payment {
            additional: vec![AdditionalCost::Discard(s.find_in_hand(P0, c).unwrap())],
            ..Payment::from_pool()
        };
        activate(&s, P0, s.battlefield[0], 0, vec![], payment)
    };
    assert!(discard(&SHOCK).is_err());
    let s = resolve_top(&discard(&GRIZZLY_BEARS).unwrap());
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_in_hand(P0, &SERRA_ANGEL).is_some());
}
