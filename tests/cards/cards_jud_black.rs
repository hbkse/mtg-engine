//! Behaviour tests for the black Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Balthor the Defiled: every black and red creature card, to its owner.
#[test]
fn balthor_the_defiled_raises_both_graveyards() {
    let s = Scenario::new()
        .battlefield(P0, &[BALTHOR_THE_DEFILED])
        .graveyard(P0, &[ZOMBIE_CANNIBAL, GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Black, 3)
        .build();
    let it = s.find_on_battlefield(P0, &BALTHOR_THE_DEFILED).unwrap();
    let i = ability_index(&s, it, "Each player returns");
    let s = resolve_top(&activate(&s, P0, it, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &ZOMBIE_CANNIBAL).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.exile.len(), 1);
}

/// Cabal Therapy: the name is chosen as it resolves; flashback eats a
/// creature.
#[test]
fn cabal_therapy_discards_every_named_card() {
    let s = Scenario::new()
        .graveyard(P0, &[CABAL_THERAPY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK, OPT])
        .build();
    let card = s.find_in_graveyard(P0, &CABAL_THERAPY).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let paid = Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: vec![AdditionalCost::Sacrifice(bears)],
        ..Payment::default()
    };
    let s = cast_from(&s, P0, card, vec![Target::Player(P1)], paid).unwrap();
    let s = name(&resolve_top(&s), P0, "Shock");
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P1).graveyard.len(), 2);
}

/// Grave Consequences: each may exile cards, then pays for those left.
#[test]
fn grave_consequences_charges_for_cards_kept() {
    let s = Scenario::new()
        .hand(P0, &[GRAVE_CONSEQUENCES])
        .graveyard(P0, &[SHOCK, OPT])
        .graveyard(P1, &[SHOCK, OPT, PONDER])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let mine = s.player(P0).graveyard.clone();
    let theirs = s.player(P1).graveyard[..1].to_vec();
    let s = cast(&s, P0, &GRAVE_CONSEQUENCES, vec![], Payment::from_pool());
    let s = choose(&resolve_top(&s), P0, mine);
    let s = choose(&s, P1, theirs);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert_eq!(s.exile.len(), 3);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Guiltfeeder: unblocked, a point for each card in the graveyard.
#[test]
fn guiltfeeder_counts_the_defenders_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[GUILTFEEDER])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK, OPT, PONDER])
        .build();
    let it = s.find_on_battlefield(P0, &GUILTFEEDER).unwrap();
    let s = attack(&to_declare_attackers(&s), P0, &[it], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 17);
}

/// Masked Gorgon: green and white creatures can't be hurt by Gorgons.
#[test]
fn masked_gorgon_protects_green_and_white_from_gorgons() {
    let s = Scenario::new()
        .battlefield(P0, &[MASKED_GORGON])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let it = s.find_on_battlefield(P0, &MASKED_GORGON).unwrap();
    for (c, dies) in [(GRIZZLY_BEARS, false), (HILL_GIANT, true)] {
        let blocker = s.find_on_battlefield(P1, &c).unwrap();
        let s = attack(&to_declare_attackers(&s), P0, &[it], P1);
        let s = block(&to_declare_blockers(&s), P1, blocker, it);
        let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
        assert_eq!(s.find_in_graveyard(P1, &c).is_some(), dies);
    }
}

/// Rats' Feast: X cards, all from one graveyard.
#[test]
fn rats_feast_eats_from_a_single_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[RATS_FEAST])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[SHOCK, OPT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let theirs: Vec<_> = s.player(P1).graveyard.iter().map(|c| obj(*c)).collect();
    let card = s.find_in_hand(P0, &RATS_FEAST).unwrap();
    let go = |targets| {
        let a = GameAction::cast(P0, card)
            .x(2)
            .targets(targets)
            .payment(Payment::from_pool())
            .build();
        apply(&s, a, &ApplyFlags::NONE)
    };
    assert!(go(vec![theirs[0], obj(s.player(P0).graveyard[0])]).is_err());
    assert_eq!(resolve_top(&go(theirs).unwrap()).exile.len(), 2);
}

/// Treacherous Werewolf's ruling: it doesn't count itself for threshold.
#[test]
fn treacherous_werewolf_needs_threshold_before_it_dies() {
    for (cards, life) in [(6, 20), (7, 16)] {
        let s = Scenario::new()
            .battlefield(P0, &[TREACHEROUS_WEREWOLF])
            .graveyard(P0, &vec![FOREST; cards])
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let it = s.find_on_battlefield(P0, &TREACHEROUS_WEREWOLF).unwrap();
        let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
        assert_eq!(resolve_stack(&s).player(P0).life, life);
    }
}
