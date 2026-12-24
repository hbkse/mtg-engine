//! Rivals of Ixalan (RIX): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn wayward_swordtooth_attacks_only_with_the_citys_blessing() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYWARD_SWORDTOOTH])
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[FOREST, FOREST])
        .build();
    let me = s.find_on_battlefield(P0, &WAYWARD_SWORDTOOTH).unwrap();
    // You may play an additional land: two lands this turn; the second is
    // the tenth permanent.
    let s = play_land(&s, P0, &FOREST);
    assert!(!s.player(P0).citys_blessing, "nine permanents");
    let s = play_land(&s, P0, &FOREST);
    assert!(s.player(P0).citys_blessing);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[me], P1);
    assert!(s.object(me).unwrap().tapped);
}

#[test]
fn wayward_swordtooth_cant_attack_without_the_blessing() {
    let s = Scenario::new()
        .battlefield(P0, &[WAYWARD_SWORDTOOTH])
        .build();
    let me = s.find_on_battlefield(P0, &WAYWARD_SWORDTOOTH).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let attacking = GameAction::declare_attackers(
        P0,
        vec![AttackDeclaration {
            attacker: me,
            target: AttackTarget::Player(P1),
        }],
    )
    .build();
    assert!(apply(&s, attacking, &ApplyFlags::NONE).is_err());
}

/// Passes until the stack is empty (or a decision is pending).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, t: Target) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![t],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn bolt(s: &GameState, target: Target) -> GameState {
    cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

fn alive(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.zone == Zone::Battlefield)
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

// ----- Cacophodon ---------------------------------------------------------

#[test]
fn cacophodon_untaps_a_target_permanent_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[CACOPHODON])
        .battlefield_tapped(P1, &[FOREST])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &CACOPHODON).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = resolve_top(&bolt(&s, Target::Object(me)));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(forest)]));
    assert!(!s.object(forest).unwrap().tapped);
}

// ----- Cherished Hatchling ------------------------------------------------

#[test]
fn cherished_hatchling_gives_dinosaurs_flash_and_a_fight_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CHERISHED_HATCHLING, MOUNTAIN, FOREST, FOREST, FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, ORAZCA_FRILLBACK, GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let lands: Vec<ObjectId> = s.find_all_on_battlefield(P0, &FOREST);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let hatchling = s.find_on_battlefield(P0, &CHERISHED_HATCHLING).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    // Without its death: no flash for Dinosaurs in combat.
    let early = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    assert!(
        try_cast(&early, P0, &ORAZCA_FRILLBACK, vec![], Payment::tap(&lands)).is_err(),
        "no flash yet"
    );
    // Hatchling dies to a bolt.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(hatchling)],
        Payment::tap(&[mountain]),
    ));
    assert!(!alive(&s, hatchling));
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    // Not a Dinosaur: still sorcery speed.
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::tap(&lands)).is_err());
    let s = try_cast(&s, P0, &ORAZCA_FRILLBACK, vec![], Payment::tap(&lands)).unwrap();
    // The cast trigger gives the spell its ability, then the spell resolves.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&s));
    // The Dinosaur gained "may fight another target creature".
    let frillback = s.find_on_battlefield(P0, &ORAZCA_FRILLBACK).unwrap();
    assert!(
        refused_targets(&s, Target::Object(frillback)),
        "another creature"
    );
    let s = option(
        &settle_to_choice(&choose_targets(&s, P0, vec![Target::Object(giant)])),
        P0,
        1,
    );
    assert!(!alive(&s, giant), "4 damage kills the 3/3");
    assert!(!alive(&s, frillback), "and takes 3");
}

fn settle_to_choice(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Crested Herdcaller / Jungleborn Pioneer ----------------------------

#[test]
fn crested_herdcaller_makes_a_dinosaur_token() {
    let s = Scenario::new()
        .hand(P0, &[CRESTED_HERDCALLER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &CRESTED_HERDCALLER,
        vec![],
        Payment::from_pool(),
    ));
    let token = s.find_on_battlefield_named(P0, "Dinosaur Token").unwrap();
    assert_eq!((s.power(token), s.toughness(token)), (Some(3), Some(3)));
    assert!(s.has_keyword(token, Keyword::Trample));
    let me = s.find_on_battlefield(P0, &CRESTED_HERDCALLER).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
}

#[test]
fn jungleborn_pioneer_makes_a_hexproof_merfolk() {
    let s = Scenario::new()
        .hand(P0, &[JUNGLEBORN_PIONEER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &JUNGLEBORN_PIONEER,
        vec![],
        Payment::from_pool(),
    ));
    let token = s.find_on_battlefield_named(P0, "Merfolk Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Hexproof));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

// ----- Deeproot Elite -----------------------------------------------------

#[test]
fn deeproot_elite_puts_a_counter_on_a_target_merfolk_when_another_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[DEEPROOT_ELITE, GRIZZLY_BEARS])
        .battlefield(P1, &[GILTGROVE_STALKER])
        .hand(P0, &[GILTGROVE_STALKER])
        .mana(P0, ManaType::Green, 2)
        .build();
    let elite = s.find_on_battlefield(P0, &DEEPROOT_ELITE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GILTGROVE_STALKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GILTGROVE_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, Target::Object(bears)), "Merfolk only");
    assert!(refused_targets(&s, Target::Object(theirs)), "yours only");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(elite)]));
    assert_eq!(counters_on(&s, elite), 1);
}

#[test]
fn deeproot_elite_ignores_its_own_entering() {
    let s = Scenario::new()
        .hand(P0, &[DEEPROOT_ELITE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEEPROOT_ELITE, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

// ----- Enter the Unknown --------------------------------------------------

#[test]
fn enter_the_unknown_explores_and_allows_an_additional_land() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[ENTER_THE_UNKNOWN, ISLAND, MOUNTAIN, PLAINS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENTER_THE_UNKNOWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "a land goes to hand");
    assert_eq!(counters_on(&s, bears), 0);
    let s = play_land(&s, P0, &ISLAND);
    let s = play_land(&s, P0, &MOUNTAIN);
    let card = s.find_in_hand(P0, &PLAINS).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, card).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only one additional land"
    );
}

#[test]
fn enter_the_unknown_needs_a_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[ENTER_THE_UNKNOWN])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &ENTER_THE_UNKNOWN,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Forerunner of the Heralds ------------------------------------------

#[test]
fn forerunner_of_the_heralds_searches_and_grows_with_merfolk() {
    let s = Scenario::new()
        .hand(P0, &[FORERUNNER_OF_THE_HERALDS])
        .library(P0, &[FOREST, ISLAND, GILTGROVE_STALKER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORERUNNER_OF_THE_HERALDS,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    let merfolk = find_in_library(&s, P0, &GILTGROVE_STALKER).unwrap();
    let s = choose(&s, P0, vec![merfolk]);
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&GILTGROVE_STALKER)
    );
    let me = s
        .find_on_battlefield(P0, &FORERUNNER_OF_THE_HERALDS)
        .unwrap();
    assert_eq!(counters_on(&s, me), 0, "not for itself");
}

#[test]
fn forerunner_of_the_heralds_grows_for_another_merfolk_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[FORERUNNER_OF_THE_HERALDS])
        .hand(P0, &[GILTGROVE_STALKER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let me = s
        .find_on_battlefield(P0, &FORERUNNER_OF_THE_HERALDS)
        .unwrap();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = settle(&cast(
        &s,
        P0,
        &GILTGROVE_STALKER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, me), 1);
}

// ----- Giltgrove Stalker --------------------------------------------------

#[test]
fn giltgrove_stalker_cant_be_blocked_by_power_two_or_less() {
    let s = Scenario::new()
        .battlefield(P0, &[GILTGROVE_STALKER])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let me = s.find_on_battlefield(P0, &GILTGROVE_STALKER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&attack(&s, P0, &[me], P1), GameAction::pass(P0));
    let s = to_declare_blockers(&s);
    let blocks = |b| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: me,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(bears).is_err());
    assert!(blocks(giant).is_ok());
}

// ----- Hardy Veteran ------------------------------------------------------

#[test]
fn hardy_veteran_has_extra_toughness_only_on_your_turn() {
    let mine = Scenario::new().battlefield(P0, &[HARDY_VETERAN]).build();
    let id = mine.find_on_battlefield(P0, &HARDY_VETERAN).unwrap();
    assert_eq!((mine.power(id), mine.toughness(id)), (Some(2), Some(4)));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HARDY_VETERAN])
        .build();
    let id = theirs.find_on_battlefield(P0, &HARDY_VETERAN).unwrap();
    assert_eq!((theirs.power(id), theirs.toughness(id)), (Some(2), Some(2)));
}

// ----- Jade Bearer / Jadecraft Artisan ------------------------------------

#[test]
fn jade_bearer_puts_a_counter_on_another_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[GILTGROVE_STALKER, GRIZZLY_BEARS])
        .hand(P0, &[JADE_BEARER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let merfolk = s.find_on_battlefield(P0, &GILTGROVE_STALKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &JADE_BEARER, vec![], Payment::from_pool()));
    let me = s.find_on_battlefield(P0, &JADE_BEARER).unwrap();
    assert!(refused_targets(&s, Target::Object(me)), "another");
    assert!(refused_targets(&s, Target::Object(bears)), "Merfolk");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(merfolk)]));
    assert_eq!(counters_on(&s, merfolk), 1);
}

#[test]
fn jadecraft_artisan_pumps_a_target_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[JADECRAFT_ARTISAN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &JADECRAFT_ARTISAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(4)));
}

// ----- Jadelight Ranger ---------------------------------------------------

#[test]
fn jadelight_ranger_explores_twice() {
    let s = Scenario::new()
        .hand(P0, &[JADELIGHT_RANGER])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &JADELIGHT_RANGER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    let me = s.find_on_battlefield(P0, &JADELIGHT_RANGER).unwrap();
    assert_eq!(counters_on(&s, me), 0);
}

#[test]
fn jadelight_ranger_reveals_the_same_nonland_card_twice_if_kept_on_top() {
    let s = Scenario::new()
        .hand(P0, &[JADELIGHT_RANGER])
        .library(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mut s = resolve_top(&cast(
        &s,
        P0,
        &JADELIGHT_RANGER,
        vec![],
        Payment::from_pool(),
    ));
    s = resolve_top(&s);
    // Keep the nonland card on top each time.
    for _ in 0..2 {
        if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
            s = choose(&s, P0, vec![]);
        }
    }
    let me = s.find_on_battlefield(P0, &JADELIGHT_RANGER).unwrap();
    assert_eq!(counters_on(&s, me), 2);
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

// ----- Knight of the Stampede ---------------------------------------------

#[test]
fn knight_of_the_stampede_makes_your_dinosaur_spells_cheaper() {
    let s = Scenario::new()
        .battlefield(P0, &[KNIGHT_OF_THE_STAMPEDE])
        .hand(P0, &[ORAZCA_FRILLBACK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    assert!(
        try_cast(&s, P0, &ORAZCA_FRILLBACK, vec![], Payment::from_pool()).is_ok(),
        "{{2}}{{G}} costs {{G}}"
    );
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not a Dinosaur"
    );
}

#[test]
fn knight_of_the_stampede_doesnt_help_the_opponent() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KNIGHT_OF_THE_STAMPEDE])
        .hand(P1, &[ORAZCA_FRILLBACK])
        .mana(P1, ManaType::Green, 1)
        .build();
    assert!(try_cast(&s, P1, &ORAZCA_FRILLBACK, vec![], Payment::from_pool()).is_err());
}

// ----- Orazca Frillback / Overgrown Armasaur ------------------------------

#[test]
fn orazca_frillback_is_a_four_two() {
    let s = Scenario::new().battlefield(P0, &[ORAZCA_FRILLBACK]).build();
    let id = s.find_on_battlefield(P0, &ORAZCA_FRILLBACK).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(4), Some(2)));
}

#[test]
fn overgrown_armasaur_makes_a_saproling_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[OVERGROWN_ARMASAUR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &OVERGROWN_ARMASAUR).unwrap();
    let s = settle(&bolt(&s, Target::Object(me)));
    assert!(s.find_on_battlefield_named(P0, "Saproling Token").is_some());
}

// ----- Path of Discovery --------------------------------------------------

#[test]
fn path_of_discovery_makes_your_creatures_explore_as_they_enter() {
    let s = Scenario::new()
        .battlefield(P0, &[PATH_OF_DISCOVERY])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

#[test]
fn path_of_discovery_gives_a_counter_for_a_nonland_card() {
    let s = Scenario::new()
        .battlefield(P0, &[PATH_OF_DISCOVERY])
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![]);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(counters_on(&s, bears), 1);
}

#[test]
fn path_of_discovery_ignores_opposing_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[PATH_OF_DISCOVERY])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

// ----- Polyraptor ---------------------------------------------------------

#[test]
fn polyraptor_copies_itself_when_dealt_damage_without_damage_or_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[POLYRAPTOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &POLYRAPTOR).unwrap();
    let s = settle(&bolt(&s, Target::Object(me)));
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Polyraptor")
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 2);
    let token = *copies.iter().find(|id| **id != me).unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!(s.object(token).unwrap().damage, 0);
    assert_eq!((s.power(token), s.toughness(token)), (Some(5), Some(5)));
}

// ----- Strength of the Pack -----------------------------------------------

#[test]
fn strength_of_the_pack_puts_two_counters_on_each_of_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .hand(P0, &[STRENGTH_OF_THE_PACK])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRENGTH_OF_THE_PACK,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(counters_on(&s, bears), 2);
    assert_eq!(counters_on(&s, giant), 2);
    assert_eq!(counters_on(&s, lions), 0);
}

// ----- Swift Warden -------------------------------------------------------

#[test]
fn swift_warden_has_flash_and_gives_a_merfolk_hexproof() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[GILTGROVE_STALKER, GRIZZLY_BEARS, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[SWIFT_WARDEN])
        .build();
    let merfolk = s.find_on_battlefield(P0, &GILTGROVE_STALKER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let s = resolve_top(&try_cast(&s, P0, &SWIFT_WARDEN, vec![], Payment::tap(&forests)).unwrap());
    assert!(refused_targets(&s, Target::Object(bears)), "Merfolk only");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(merfolk)]));
    assert!(s.has_keyword(merfolk, Keyword::Hexproof));
    assert!(!s.has_keyword(bears, Keyword::Hexproof));
}

// ----- Tendershoot Dryad --------------------------------------------------

#[test]
fn tendershoot_dryad_makes_a_saproling_each_upkeep_and_pumps_them_with_the_blessing() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[TENDERSHOOT_DRYAD])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    // The next upkeep is P0's.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    let sap = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
    assert_eq!((s.power(sap), s.toughness(sap)), (Some(1), Some(1)));
    // Then P1's upkeep: another one.
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Saproling Token")
            .count(),
        2
    );
}

#[test]
fn tendershoot_dryad_pumps_saprolings_with_the_citys_blessing() {
    for (forests, pumped) in [(9, true), (4, false)] {
        let s = Scenario::new()
            .step(Step::End)
            .active_player(P1)
            .battlefield(P0, &[TENDERSHOOT_DRYAD])
            .battlefield(P0, &vec![FOREST; forests])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let s = settle(&s);
        assert_eq!(s.player(P0).citys_blessing, pumped);
        let sap = s.find_on_battlefield_named(P0, "Saproling Token").unwrap();
        let size = if pumped { 3 } else { 1 };
        assert_eq!((s.power(sap), s.toughness(sap)), (Some(size), Some(size)));
        let dryad = s.find_on_battlefield(P0, &TENDERSHOOT_DRYAD).unwrap();
        assert_eq!(s.power(dryad), Some(2), "only Saprolings");
    }
}

// ----- Thunderherd Migration ----------------------------------------------

#[test]
fn thunderherd_migration_fetches_a_basic_land_tapped() {
    let build = |hand: &[OracleId], green: u32| {
        Scenario::new()
            .hand(P0, &[THUNDERHERD_MIGRATION])
            .hand(P0, hand)
            .library(P0, &[ISLAND, FOREST])
            .mana(P0, ManaType::Green, green)
            .build()
    };
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    let s = build(&[], 2);
    assert!(
        try_cast(
            &s,
            P0,
            &THUNDERHERD_MIGRATION,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_err()
    );
    let s = build(&[], 3);
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &THUNDERHERD_MIGRATION,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)]),
        )
        .unwrap(),
    );
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
}

#[test]
fn thunderherd_migration_can_reveal_a_dinosaur_instead() {
    let s = Scenario::new()
        .hand(
            P0,
            &[THUNDERHERD_MIGRATION, ORAZCA_FRILLBACK, GRIZZLY_BEARS],
        )
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let dino = s.find_in_hand(P0, &ORAZCA_FRILLBACK).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::OneOf(0), AdditionalCost::Reveal(c)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &THUNDERHERD_MIGRATION, vec![], pay(bears)).is_err());
    assert!(try_cast(&s, P0, &THUNDERHERD_MIGRATION, vec![], pay(dino)).is_ok());
}

// ----- World Shaper -------------------------------------------------------

#[test]
fn world_shaper_may_mill_three_when_attacking() {
    for (answer, milled) in [(1, 3), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[WORLD_SHAPER])
            .unknown_library(P0, 6)
            .build();
        let me = s.find_on_battlefield(P0, &WORLD_SHAPER).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = attack(&s, P0, &[me], P1);
        let s = option(&resolve_top(&s), P0, answer);
        assert_eq!(s.player(P0).graveyard.len(), milled);
    }
}

#[test]
fn world_shaper_returns_all_your_lands_tapped_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[WORLD_SHAPER])
        .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .graveyard(P1, &[MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &WORLD_SHAPER).unwrap();
    // Three damage kills the 3/3.
    let s = settle(&bolt(&s, Target::Object(me)));
    for land in [FOREST, ISLAND] {
        let id = s.find_on_battlefield(P0, &land).unwrap();
        assert!(s.object(id).unwrap().tapped);
    }
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &MOUNTAIN).is_none());
    assert!(s.find_in_graveyard(P1, &MOUNTAIN).is_some());
}
