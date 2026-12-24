//! Behaviour tests for the green Legions (LGN) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Feral Throwback: two counters for each Beast card revealed; provoke has
/// a creature untap and block it.
#[test]
fn feral_throwback_amplifies_and_provokes() {
    let beast = CardDefinition::creature(OracleId::new("beast"), "beast", "{9}", &["Beast"], 1, 1);
    let s = Scenario::new()
        .hand(P0, &[FERAL_THROWBACK, GRIZZLY_BEARS])
        .card_in_hand(P0, beast)
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FERAL_THROWBACK,
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EnterRevealing { candidates, .. }) = s.pending.clone() else {
        panic!("{:?}", s.pending)
    };
    assert_eq!(candidates.len(), 1);
    let s = choose(&s, P0, candidates);
    let id = s.find_on_battlefield(P0, &FERAL_THROWBACK).unwrap();
    assert_eq!(s.power(id), Some(5));

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FERAL_THROWBACK])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &FERAL_THROWBACK).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = attack(&s, P0, &[id], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert!(!s.object(bears).unwrap().tapped);
    let s = to_declare_blockers(&s);
    assert!(try_declare_blocks(&s, P1, &[]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, id)]).is_ok());
}

/// Berserk Murlodont: any Beast, +1/+1 for each creature blocking it, once.
#[test]
fn berserk_murlodont_grows_for_each_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BERSERK_MURLODONT, RAVENOUS_BALOTH])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let baloth = bf(&s, P0, &RAVENOUS_BALOTH);
    let blockers = s.permanents_controlled_by(P1);
    let s = to_declare_blockers(&attack(&s, P0, &[baloth], P1));
    let blocks: Vec<_> = blockers.iter().map(|b| (*b, baloth)).collect();
    let s = try_declare_blocks(&s, P1, &blocks).unwrap();
    assert_eq!(s.stack.len(), 1);
    assert_eq!(pt(&resolve_top(&s), baloth), (6, 6));
}

/// Caller of the Claw: your nontoken creatures that died this turn.
#[test]
fn caller_of_the_claw_avenges_the_dead() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[AKROMAS_VENGEANCE, CALLER_OF_THE_CLAW])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = play(&s, P0, &AKROMAS_VENGEANCE, vec![]);
    let s = Scenario::new().mana(P0, ManaType::Green, 3).add_to(&s);
    let s = resolve_top(&play(&s, P0, &CALLER_OF_THE_CLAW, vec![]));
    assert_eq!(s.creatures_controlled_by(P0).len(), 3);
}

/// Elvish Soultiller: your creature cards of one type, back into the
/// library.
#[test]
fn elvish_soultiller_shuffles_a_type_back() {
    let s = Scenario::new()
        .battlefield(P0, &[ELVISH_SOULTILLER])
        .graveyard(P0, &[ELVISH_WARRIOR, GRIZZLY_BEARS])
        .graveyard(P1, &[ELVISH_WARRIOR])
        .hand(P0, &[AKROMAS_VENGEANCE])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&play(&s, P0, &AKROMAS_VENGEANCE, vec![]));
    let s = name(&s, P0, "Elf");
    // The Warrior and the Soultiller itself.
    assert_eq!(s.player(P0).library.len(), 2);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &ELVISH_WARRIOR).is_some());
}

/// Quick Sliver: any player's Sliver spells, as though they had flash.
#[test]
fn quick_sliver_lets_anyone_flash_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[QUICK_SLIVER])
        .hand(P1, &[PREDATORY_SLIVER, GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 4)
        .build();
    let s = act(&s, GameAction::pass(P0));
    assert!(try_cast(&s, P1, &PREDATORY_SLIVER, vec![], Payment::from_pool()).is_ok());
    assert!(try_cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err());
}

/// Primal Whisperer: +2/+2 for each face-down creature.
#[test]
fn primal_whisperer_counts_the_hidden() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_WHISPERER])
        .hand(P0, &[TOWERING_BALOTH])
        .mana(P0, ManaType::Green, 3)
        .build();
    let (s, _) = play_face_down(&s, P0, &TOWERING_BALOTH);
    assert_eq!(pt(&s, bf(&s, P0, &PRIMAL_WHISPERER)), (4, 4));
}

/// Brood Sliver: the controller of the Sliver that dealt the damage gets the
/// token.
#[test]
fn brood_sliver_breeds_for_the_slivers_controller() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BROOD_SLIVER])
        .battlefield(P1, &[PREDATORY_SLIVER])
        .build();
    let sliver = bf(&s, P1, &PREDATORY_SLIVER);
    let s = attack(&to_declare_attackers(&s), P1, &[sliver], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = option(&resolve_top(&s), P1, 1);
    assert_eq!(s.creatures_controlled_by(P1).len(), 2);
    assert_eq!(s.creatures_controlled_by(P0).len(), 1);
}
