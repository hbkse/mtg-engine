//! Behaviour tests for the multicolour cards of Unfinity (UNF): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// P0's combat with Captain Rex Nebula's trigger resolved on `target`.
fn crashing(s: &GameState, target: ObjectId) -> GameState {
    let s = advance_until(s, |s| s.pending.is_some());
    let s = choose_targets(&s, P0, vec![Target::Object(target)]);
    resolve_top(&s)
}

/// It keeps its supertypes and abilities, loses its other types, and has its
/// mana value for power and toughness, until end of turn.
#[test]
fn captain_rex_nebula_turns_a_permanent_into_a_vehicle() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CAPTAIN_REX_NEBULA, MONOXA_MIDWAY_MANAGER, GRIZZLY_BEARS],
        )
        .build();
    let monoxa = bf(&s, P0, &MONOXA_MIDWAY_MANAGER);
    let s = crashing(&s, monoxa);
    let c = s.characteristics(monoxa).unwrap();
    assert_eq!(c.types, vec![CardType::Artifact]);
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()]);
    assert!(c.supertypes.contains(&Supertype::Legendary));
    assert!(ability_index(&s, monoxa, "{6}") < c.abilities.len());
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let crew = s
        .ability_list(monoxa)
        .iter()
        .position(|a| *a == Ability::crew(2))
        .expect("crew 2");
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![bears])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, monoxa, crew, vec![], pay).unwrap());
    let c = s.characteristics(monoxa).unwrap();
    assert!(c.is_creature() && c.has_type(CardType::Artifact));
    assert_eq!(c.subtypes, vec!["Vehicle".to_string()]);
    assert_eq!(pt(&s, monoxa), (4, 4));
    let s = to_next_turn(&s);
    let c = s.characteristics(monoxa).unwrap();
    assert_eq!(c.types, vec![CardType::Creature]);
    assert_eq!(pt(&s, monoxa), (3, 3));
}

/// Crash Land: a result equal to its mana value sacrifices it, and then it
/// deals that much to any target; any other does nothing.
#[test]
fn captain_rex_nebula_crash_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[CAPTAIN_REX_NEBULA, HILL_GIANT, GRIZZLY_BEARS])
        .unknown_library(P1, 3)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = crashing(&s, giant);
    let crew = s
        .ability_list(giant)
        .iter()
        .position(|a| *a == Ability::crew(2))
        .unwrap();
    let pay = Payment {
        additional: vec![AdditionalCost::Tap(vec![bf(&s, P0, &GRIZZLY_BEARS)])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, giant, crew, vec![], pay).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[giant], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.player(P1).life, 16);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let hit = resolve_top(&next_rolls(&s, 6, &[4]));
    assert!(hit.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(hit.player(P1).life, 12);
    let miss = resolve_top(&next_rolls(&s, 6, &[3]));
    assert!(miss.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert_eq!(miss.player(P1).life, 16);
}

fn magar_makes(card: &OracleId) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .battlefield(P0, &[MAGAR_OF_THE_MAGIC_STRINGS])
        .graveyard(P0, &[card.clone(), GRIZZLY_BEARS])
        .graveyard(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Black, 2)
        .unknown_library(P1, 3)
        .build();
    let magar = bf(&s, P0, &MAGAR_OF_THE_MAGIC_STRINGS);
    let on = |target: ObjectId| {
        let target = vec![Target::Object(target)];
        activate(&s, P0, magar, 0, target, Payment::from_pool())
    };
    // Only an instant or sorcery card, in your own graveyard.
    assert!(on(s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap()).is_err());
    assert!(on(s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap()).is_err());
    let s = resolve_top(&on(s.find_in_graveyard(P0, card).unwrap()).unwrap());
    let made = s.permanents().find(|o| o.face_down).expect("made").id;
    (s, made)
}

/// The card is a 3/3 that casts a copy of itself each time it connects.
#[test]
fn magar_of_the_magic_strings_makes_a_spell_a_creature() {
    let (mut s, made) = magar_makes(&LIGHTNING_BOLT);
    assert_eq!(pt(&s, made), (3, 3));
    s.objects.get_mut(&made).unwrap().summoning_sick = false;
    let s = resolve_top(&hit_unblocked(&s, made));
    assert_eq!(s.player(P1).life, 17);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::CastCopy { copy, free: true },
        ..
    }) = s.pending
    else {
        panic!("{:?}", s.pending);
    };
    let paid = Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    let s = cast_from(&s, P0, copy, vec![Target::Player(P1)], paid).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
    assert!(s.object(made).unwrap().is_on_battlefield());
}

/// Dying, it's exiled instead.
#[test]
fn magar_of_the_magic_strings_creature_is_exiled() {
    let (s, made) = magar_makes(&DIVINATION);
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .add_to(&s);
    let s = play(&s, P0, &LIGHTNING_BOLT, vec![Target::Object(made)]);
    exiled(&s, &DIVINATION);
    assert!(s.find_in_graveyard(P0, &DIVINATION).is_none());
}

#[test]
fn monoxa_gains_more_for_a_higher_roll() {
    let s = Scenario::new()
        .battlefield(P0, &[MONOXA_MIDWAY_MANAGER])
        .mana(P0, ManaType::Black, 6)
        .build();
    let monoxa = bf(&s, P0, &MONOXA_MIDWAY_MANAGER);
    let i = ability_index(&s, monoxa, "{6}");
    let all = [Keyword::FirstStrike, Keyword::Menace, Keyword::Lifelink];
    for (result, gained) in [(2, 0), (3, 1), (4, 2), (5, 3), (6, 3)] {
        let pay = Payment::from_pool();
        let s = activate(&s, P0, monoxa, i, vec![], pay).unwrap();
        let s = resolve_stack(&next_rolls(&s, 6, &[result]));
        for (n, keyword) in all.iter().enumerate() {
            assert_eq!(s.has_keyword(monoxa, *keyword), n < gained, "{result}");
        }
        assert!(!to_next_turn(&s).has_keyword(monoxa, Keyword::FirstStrike));
    }
}

/// A counter for each die, and trample from the third on, this turn.
#[test]
fn the_space_family_goblinson_grows_with_each_die() {
    let s = Scenario::new()
        .battlefield(P0, &[THE_SPACE_FAMILY_GOBLINSON])
        .hand(P0, &[CIRCUITS_ACT, CLOWNING_AROUND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let family = bf(&s, P0, &THE_SPACE_FAMILY_GOBLINSON);
    let one = resolve_stack(&play(&s, P0, &CLOWNING_AROUND, vec![]));
    assert_eq!(pt(&one, family), (2, 2));
    assert!(!one.has_keyword(family, Keyword::Trample));
    let pay = Payment::from_pool();
    let s = resolve_top(&cast(&s, P0, &CIRCUITS_ACT, vec![], pay));
    assert!(
        s.has_keyword(family, Keyword::Trample),
        "before the triggers"
    );
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, family), (4, 4));
}
