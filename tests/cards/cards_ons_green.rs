//! Onslaught (ONS): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Animal Magnetism: the opponent chooses the creature; the rest goes to
/// the graveyard.
#[test]
fn animal_magnetism_lets_the_opponent_choose() {
    let s = Scenario::new()
        .hand(P0, &[ANIMAL_MAGNETISM])
        .library(
            P0,
            &[FOREST, GRIZZLY_BEARS, SHOCK, HILL_GIANT, FOREST, STORM_CROW],
        )
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = play(&s, P0, &ANIMAL_MAGNETISM, vec![]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P1, vec![bears]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Four cards and the spell.
    assert_eq!(s.player(P0).graveyard.len(), 5);
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Birchlore Rangers: a mana ability tapping two Elves, summoning-sick ones
/// too.
#[test]
fn birchlore_rangers_tap_elves_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[BIRCHLORE_RANGERS, ELVISH_WARRIOR])
        .build();
    let elves = s.permanents_controlled_by(P0);
    let rangers = bf(&s, P0, &BIRCHLORE_RANGERS);
    let i = s
        .characteristics(rangers)
        .unwrap()
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, rangers, i, tapping(&elves), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(elves.iter().all(|id| s.object(*id).unwrap().tapped));
}

/// Bloodline Shaman: to hand only as a creature card of the chosen type.
#[test]
fn bloodline_shaman_guesses_the_top_card() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODLINE_SHAMAN])
        .library(P0, &[GRIZZLY_BEARS])
        .build();
    let s = use_ability(&s, P0, &BLOODLINE_SHAMAN, "Choose a creature", vec![]).unwrap();
    let s = resolve_top(&s);
    let right = name(&s, P0, "Bear");
    assert!(right.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let wrong = name(&s, P0, "Elf");
    assert!(wrong.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

/// Broodhatch Nantuko: as many Insects as the damage dealt to it.
#[test]
fn broodhatch_nantuko_hatches_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BROODHATCH_NANTUKO])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let nantuko = bf(&s, P0, &BROODHATCH_NANTUKO);
    let s = play(&s, P0, &SHOCK, vec![Target::Object(nantuko)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
}

/// Chain of Acid: the destroyed permanent's controller may copy it for free.
#[test]
fn chain_of_acid_copies_for_free() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P0, &[CHAIN_OF_ACID])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (mine, theirs) = (bf(&s, P0, &FOREST), bf(&s, P1, &FOREST));
    let s = play(&s, P0, &CHAIN_OF_ACID, vec![Target::Object(theirs)]);
    let s = option(&s, P1, 1);
    let s = resolve_top(&choose_targets(&s, P1, vec![Target::Object(mine)]));
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.stack.is_empty());
}

/// Elvish Guidance: extra mana for the land's controller, without the stack.
#[test]
fn elvish_guidance_adds_for_each_elf() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, ELVISH_WARRIOR])
        .battlefield(P1, &[ELVISH_WARRIOR])
        .attached(P0, &ELVISH_GUIDANCE, P0, &FOREST)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

/// Gigapede: only from the graveyard, for a card.
#[test]
fn gigapede_returns_for_a_discard() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .graveyard(P0, &[GIGAPEDE])
        .hand(P0, &[SHOCK, FOREST])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_in_graveyard(P0, &GIGAPEDE).is_some());
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &GIGAPEDE).is_some());
    assert!(s.find_in_graveyard(P0, &SHOCK).is_some());
}

/// Kamahl, Fist of Krosa: a land becomes a 1/1 creature that's still a land.
#[test]
fn kamahl_animates_and_overruns() {
    let s = Scenario::new()
        .battlefield(P0, &[KAMAHL_FIST_OF_KROSA, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let kamahl = &KAMAHL_FIST_OF_KROSA;
    let target = vec![Target::Object(forest)];
    let s = resolve_top(&use_ability(&s, P0, kamahl, "Target land", target).unwrap());
    assert_eq!(pt(&s, forest), (1, 1));
    let types = s.characteristics(forest).unwrap().types;
    assert!(types.contains(&CardType::Land) && types.contains(&CardType::Creature));
    let s = resolve_top(&use_ability(&s, P0, kamahl, "+3/+3", vec![]).unwrap());
    assert_eq!(pt(&s, forest), (4, 4));
    assert!(s.has_keyword(bf(&s, P0, kamahl), Keyword::Trample));
}

/// Kamahl's Summons: a Bear for each creature card its owner revealed.
#[test]
fn kamahls_summons_makes_bears_for_everyone() {
    let s = Scenario::new()
        .hand(P0, &[KAMAHLS_SUMMONS, GRIZZLY_BEARS, HILL_GIANT, SHOCK])
        .hand(P1, &[STORM_CROW])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = play(&s, P0, &KAMAHLS_SUMMONS, vec![]);
    let mine = [&GRIZZLY_BEARS, &HILL_GIANT].map(|c| s.find_in_hand(P0, c).unwrap());
    let crow = s.find_in_hand(P1, &STORM_CROW).unwrap();
    let s = choose(&choose(&s, P0, mine.to_vec()), P1, vec![crow]);
    assert_eq!(s.creatures_controlled_by(P0).len(), 2);
    assert_eq!(s.creatures_controlled_by(P1).len(), 1);
    assert_eq!(s.player(P0).hand.len(), 3);
}

/// Leery Fogbeast: blocked, nothing deals combat damage that turn.
#[test]
fn leery_fogbeast_fogs_when_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LEERY_FOGBEAST, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (beast, giant) = (bf(&s, P0, &LEERY_FOGBEAST), bf(&s, P0, &HILL_GIANT));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[beast, giant], P1);
    let s = block(&to_declare_blockers(&s), P1, bears, beast);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}

/// Run Wild: trample and a regeneration ability of the creature's own.
#[test]
fn run_wild_grants_regeneration() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[RUN_WILD, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let payment = |pool: &[usize]| Payment {
        pool: Some(pool.to_vec()),
        ..Payment::default()
    };
    let at = vec![Target::Object(bears)];
    let s = resolve_top(&cast(&s, P0, &RUN_WILD, at.clone(), payment(&[0])));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let i = ability_index(&s, bears, "Regenerate");
    let s = resolve_top(&activate(&s, P0, bears, i, vec![], payment(&[0])).unwrap());
    let s = play(&s, P0, &SHOCK, at);
    assert!(s.object(bears).unwrap().tapped);
}

/// Serpentine Basilisk: what it damaged dies at end of combat.
#[test]
fn serpentine_basilisk_destroys_at_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SERPENTINE_BASILISK])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (basilisk, giant) = (bf(&s, P0, &SERPENTINE_BASILISK), bf(&s, P1, &HILL_GIANT));
    let s = attack(&s, P0, &[basilisk], P1);
    let s = block(&to_declare_blockers(&s), P1, giant, basilisk);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
}

/// Stag Beetle: a counter for each other creature as it enters.
#[test]
fn stag_beetle_enters_with_a_counter_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[STAG_BEETLE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = play(&s, P0, &STAG_BEETLE, vec![]);
    assert_eq!(pt(&s, bf(&s, P0, &STAG_BEETLE)), (3, 3));
}

/// Taunting Elf: everything able to block it does.
#[test]
fn taunting_elf_draws_every_blocker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TAUNTING_ELF, HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (elf, giant) = (bf(&s, P0, &TAUNTING_ELF), bf(&s, P0, &HILL_GIANT));
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[elf, giant], P1));
    assert!(try_declare_blocks(&s, P1, &[(bears, giant)]).is_err());
    assert!(try_declare_blocks(&s, P1, &[(bears, elf)]).is_ok());
}

/// Tempting Wurm: the opponent puts any number of permanent cards, under
/// their own control.
#[test]
fn tempting_wurm_helps_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[TEMPTING_WURM])
        .hand(P1, &[FOREST, HILL_GIANT, SHOCK])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&play(&s, P0, &TEMPTING_WURM, vec![]));
    let hand = s.player(P1).hand.clone();
    let everything = GameAction::ChooseObjects {
        player: P1,
        objects: hand.clone(),
    };
    assert!(apply(&s, everything, &ApplyFlags::NONE).is_err(), "Shock");
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let cards = hand.into_iter().filter(|id| *id != shock).collect();
    let s = choose(&s, P1, cards);
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
}

/// Tribal Unity: +X/+X for the creatures of the type there as it resolves.
#[test]
fn tribal_unity_grows_a_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[TRIBAL_UNITY])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TRIBAL_UNITY,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (4, 4));
    assert_eq!(pt(&s, bf(&s, P0, &HILL_GIANT)), (3, 3));
}

/// Vitality Charm regenerates a Beast.
#[test]
fn vitality_charm_makes_an_insect_or_saves_a_beast() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_BALOTH])
        .hand(P0, &[VITALITY_CHARM])
        .mana(P0, ManaType::Green, 1)
        .build();
    let baloth = Target::Object(bf(&s, P0, &RAVENOUS_BALOTH));
    let mode = |targets, mode| {
        let pool = Payment::from_pool();
        resolve_top(&cast_mode(
            &s,
            P0,
            &VITALITY_CHARM,
            targets,
            pool,
            Some(mode),
        ))
    };
    assert_eq!(mode(vec![], 0).creatures_controlled_by(P0).len(), 2);
    let grown = mode(vec![baloth], 1);
    assert_eq!(pt(&grown, bf(&grown, P0, &RAVENOUS_BALOTH)), (5, 5));
    mode(vec![baloth], 2);
}
