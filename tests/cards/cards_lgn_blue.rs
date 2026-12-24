//! Legions (LGN): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// The type is added, so it's still a Sliver; every Sliver has it.
#[test]
fn mistform_sliver_adds_a_type_to_any_sliver() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFORM_SLIVER])
        .battlefield(P1, &[MEGANTIC_SLIVER])
        .active_player(P1)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let other = s.find_on_battlefield(P1, &MEGANTIC_SLIVER).unwrap();
    let i = ability_index(&s, other, "in addition");
    let s = resolve_top(&activate(&s, P1, other, i, vec![], Payment::from_pool()).unwrap());
    let s = name(&s, P1, "Goblin");
    assert_eq!(
        s.characteristics(other).unwrap().subtypes,
        vec!["Sliver".to_string(), "Goblin".to_string()]
    );
}

/// Only a creature card with morph can be put onto the battlefield, face
/// up; Dermoplasm then returns to hand. Declined, it stays.
#[test]
fn dermoplasm_swaps_with_a_morph_card() {
    let start = Scenario::new()
        .hand(P0, &[DERMOPLASM, ICEFEATHER_AVEN, BEAR_CUB])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let card = start.find_in_hand(P0, &DERMOPLASM).unwrap();
    let morph = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&start, P0, card, vec![], morph.clone()).unwrap());
    let id = s.permanents_controlled_by(P0)[0];
    let s = act(
        &s,
        GameAction::TurnFaceUp {
            player: P0,
            permanent: id,
            payment: morph,
            x: 0,
        },
    );
    let s = resolve_top(&s);
    let aven = s.find_in_hand(P0, &ICEFEATHER_AVEN).unwrap();
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let pick = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bear],
    };
    assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_on_battlefield(P0, &DERMOPLASM).is_some());
    let s = choose(&s, P0, vec![aven]);
    let aven = s.find_on_battlefield(P0, &ICEFEATHER_AVEN).unwrap();
    assert!(!s.object(aven).unwrap().face_down);
    assert!(s.find_in_hand(P0, &DERMOPLASM).is_some());
}

/// Chromeshell Crab: turned face up, its controller may swap two targets.
#[test]
fn chromeshell_crab_exchanges_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[CHROMESHELL_CRAB])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let (s, crab) = play_face_down(&s, P0, &CHROMESHELL_CRAB);
    let s = turn_face_up(&s, P0, crab, 0);
    let two = vec![Target::Object(bears), Target::Object(giant)];
    let s = option(&resolve_top(&choose_targets(&s, P0, two)), P0, 1);
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.object(giant).unwrap().controller, P0);
}

/// Riptide Mangler: the target's power as the ability resolves, for good.
#[test]
fn riptide_mangler_copies_a_power() {
    let s = Scenario::new()
        .battlefield(P0, &[RIPTIDE_MANGLER])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Blue, 2)
        .unknown_library(P1, 2)
        .build();
    let (mangler, giant) = (bf(&s, P0, &RIPTIDE_MANGLER), bf(&s, P1, &HILL_GIANT));
    let target = vec![Target::Object(giant)];
    let s = resolve_top(&use_ability(&s, P0, &RIPTIDE_MANGLER, "base power", target).unwrap());
    assert_eq!(pt(&s, mangler), (3, 3));
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, mangler), (3, 3));
}

/// Synapse Sliver: the controller of the Sliver that dealt the damage draws.
#[test]
fn synapse_sliver_lets_the_slivers_controller_draw() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SYNAPSE_SLIVER])
        .battlefield(P1, &[PREDATORY_SLIVER])
        .unknown_library(P1, 3)
        .build();
    let sliver = bf(&s, P1, &PREDATORY_SLIVER);
    let s = attack(&to_declare_attackers(&s), P1, &[sliver], P0);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = option(&resolve_top(&s), P1, 1);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Voidmage Apprentice counters a spell as it's turned face up, in response.
#[test]
fn voidmage_apprentice_counters_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[VOIDMAGE_APPRENTICE])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 7)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (s, apprentice) = play_face_down(&s, P0, &VOIDMAGE_APPRENTICE);
    let s = act(&s, GameAction::pass(P0));
    let shock = vec![Target::Object(apprentice)];
    let s = cast(&s, P1, &SHOCK, shock, Payment::from_pool());
    let shock = Target::Object(spell_at(&s, 0));
    let s = turn_face_up(&act(&s, GameAction::pass(P1)), P0, apprentice, 0);
    let s = resolve_stack(&choose_targets(&s, P0, vec![shock]));
    assert!(s.find_on_battlefield(P0, &VOIDMAGE_APPRENTICE).is_some());
}

/// Weaver of Lies: any number of other creatures with morph, face up ones.
#[test]
fn weaver_of_lies_turns_others_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[TOWERING_BALOTH, WHIPCORDER])
        .hand(P0, &[WEAVER_OF_LIES])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let (baloth, whip) = (bf(&s, P1, &TOWERING_BALOTH), bf(&s, P1, &WHIPCORDER));
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, weaver) = play_face_down(&s, P0, &WEAVER_OF_LIES);
    let s = turn_face_up(&s, P0, weaver, 0);
    for illegal in [bears, weaver] {
        let action = GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(illegal)],
        };
        assert!(apply(&s, action, &ApplyFlags::NONE).is_err());
    }
    let both = vec![Target::Object(baloth), Target::Object(whip)];
    let s = resolve_top(&choose_targets(&s, P0, both));
    assert_eq!(pt(&s, baloth), (2, 2));
    assert!(s.object(whip).unwrap().face_down);
}
