//! Rivals of Ixalan (RIX): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Passes until the stack is empty (or a decision is pending).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn to_declare_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

/// P0 casts Lightning Bolt (from hand, paid from the pool) at `target`.
fn bolt(s: &GameState, target: Target) -> GameState {
    cast(s, P0, &LIGHTNING_BOLT, vec![target], Payment::from_pool())
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

// ----- Baffling End -------------------------------------------------------

#[test]
fn baffling_end_exiles_a_cheap_creature_and_gives_a_dinosaur_when_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[SAVANNAH_LIONS])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BAFFLING_END, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(&s, P0, &BAFFLING_END, vec![], Payment::from_pool()));
    // Mana value 3 or less, an opponent's creature.
    for bad in [giant, lions] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    // The exile is permanent: Disenchant on Baffling End doesn't return it.
    let end = s.find_on_battlefield(P0, &BAFFLING_END).unwrap();
    let s = cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(end)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    // Target opponent creates a 3/3 Dinosaur with trample.
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let dino = s.find_on_battlefield_named(P1, "Dinosaur Token").unwrap();
    assert_eq!((s.power(dino), s.toughness(dino)), (Some(3), Some(3)));
    assert!(s.has_keyword(dino, Keyword::Trample));
    assert_eq!(count_named(&s, P0, "Dinosaur Token"), 0);
}

/// The two abilities are independent: with nothing to exile, the Dinosaur
/// still arrives when it leaves.
#[test]
fn baffling_end_still_makes_a_dinosaur_when_the_first_ability_has_no_target() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BAFFLING_END, DISENCHANT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P0, &BAFFLING_END, vec![], Payment::from_pool()));
    assert!(s.pending.is_none(), "no legal target: trigger removed");
    let end = s.find_on_battlefield(P0, &BAFFLING_END).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(end)],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(s.find_on_battlefield_named(P1, "Dinosaur Token").is_some());
}

// ----- Bishop of Binding --------------------------------------------------

#[test]
fn bishop_of_binding_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[SAVANNAH_LIONS])
        .hand(P0, &[BISHOP_OF_BINDING, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BISHOP_OF_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let bishop = s.find_on_battlefield(P0, &BISHOP_OF_BINDING).unwrap();
    let s = settle(&bolt(&s, Target::Object(bishop)));
    assert!(s.find_on_battlefield(P0, &BISHOP_OF_BINDING).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn bishop_of_binding_pumps_a_vampire_by_the_exiled_cards_power() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P0, &[EXULTANT_SKYMARCHER, SAVANNAH_LIONS])
        .hand(P0, &[BISHOP_OF_BINDING])
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BISHOP_OF_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let bishop = s.find_on_battlefield(P0, &BISHOP_OF_BINDING).unwrap();
    let sky = s.find_on_battlefield(P0, &EXULTANT_SKYMARCHER).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    // Through the opponent's turn to P0's next declare attackers.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bishop, sky], P1);
    let bad = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(lions)],
        },
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err(), "target Vampire");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(sky)]));
    // Hill Giant's power 3.
    assert_eq!((s.power(sky), s.toughness(sky)), (Some(5), Some(6)));
    assert_eq!(s.power(bishop), Some(1));
}

// ----- Blazing Hope -------------------------------------------------------

#[test]
fn blazing_hope_needs_power_at_least_your_life_total() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[BLAZING_HOPE])
        .mana(P0, ManaType::White, 1)
        .life(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLAZING_HOPE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLAZING_HOPE,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.oracle_id == Some(HILL_GIANT))),
        "exiled"
    );
}

#[test]
fn blazing_hope_refuses_a_creature_with_less_power_than_your_life() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BLAZING_HOPE])
        .mana(P0, ManaType::White, 1)
        .life(P0, 4)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BLAZING_HOPE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Cleansing Ray ------------------------------------------------------

#[test]
fn cleansing_ray_destroys_a_vampire_or_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[EXULTANT_SKYMARCHER, GRIZZLY_BEARS, BAFFLING_END])
        .hand(P0, &[CLEANSING_RAY])
        .mana(P0, ManaType::White, 2)
        .build();
    let sky = s.find_on_battlefield(P1, &EXULTANT_SKYMARCHER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let end = s.find_on_battlefield(P1, &BAFFLING_END).unwrap();
    // Mode 0 targets only Vampires, mode 1 only enchantments.
    for (mode, bad) in [(0, bears), (0, end), (1, sky), (1, bears)] {
        let r = apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, &CLEANSING_RAY).unwrap())
                .targets(vec![Target::Object(bad)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "mode {mode} refuses {bad:?}");
    }
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &CLEANSING_RAY,
        vec![Target::Object(sky)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(
        after
            .find_on_battlefield(P1, &EXULTANT_SKYMARCHER)
            .is_none()
    );
    assert!(after.find_on_battlefield(P1, &BAFFLING_END).is_some());
    let after = resolve_top(&cast_mode(
        &s,
        P0,
        &CLEANSING_RAY,
        vec![Target::Object(end)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(after.find_on_battlefield(P1, &BAFFLING_END).is_none());
    assert!(
        after
            .find_on_battlefield(P1, &EXULTANT_SKYMARCHER)
            .is_some()
    );
}

// ----- Everdawn Champion --------------------------------------------------

#[test]
fn everdawn_champion_takes_noncombat_damage_but_not_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[EVERDAWN_CHAMPION])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let champ = s.find_on_battlefield(P0, &EVERDAWN_CHAMPION).unwrap();
    let s = settle(&bolt(&s, Target::Object(champ)));
    assert!(s.find_on_battlefield(P0, &EVERDAWN_CHAMPION).is_none());

    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[EVERDAWN_CHAMPION])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P1, 3)
        .build();
    let champ = s.find_on_battlefield(P0, &EVERDAWN_CHAMPION).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = act(&attack(&s, P1, &[giant], P0), GameAction::pass(P1));
    let s = to_declare_blockers(&s);
    let s = block(&s, P0, champ, giant);
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.object(champ).unwrap().damage, 0);
    assert_eq!(s.object(giant).unwrap().damage, 2, "it still deals damage");
}

// ----- Exultant Skymarcher ------------------------------------------------

#[test]
fn exultant_skymarcher_is_a_two_three_flier() {
    let s = Scenario::new()
        .battlefield(P0, &[EXULTANT_SKYMARCHER])
        .build();
    let id = s.find_on_battlefield(P0, &EXULTANT_SKYMARCHER).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(3)));
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Famished Paladin ---------------------------------------------------

#[test]
fn famished_paladin_stays_tapped_until_you_gain_life() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield_tapped(P0, &[FAMISHED_PALADIN, GRIZZLY_BEARS])
        .hand(P0, &[INSPIRING_CLERIC])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let paladin = s.find_on_battlefield(P0, &FAMISHED_PALADIN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    assert!(!s.object(bears).unwrap().tapped, "others untap");
    assert!(s.object(paladin).unwrap().tapped, "doesn't untap");
    // Gaining life untaps it.
    let s = Scenario::new()
        .battlefield_tapped(P0, &[FAMISHED_PALADIN])
        .hand(P0, &[INSPIRING_CLERIC])
        .mana(P0, ManaType::White, 4)
        .build();
    let paladin = s.find_on_battlefield(P0, &FAMISHED_PALADIN).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.object(paladin).unwrap().tapped);
}

#[test]
fn famished_paladin_ignores_the_opponents_life_gain() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_tapped(P0, &[FAMISHED_PALADIN])
        .hand(P1, &[INSPIRING_CLERIC])
        .mana(P1, ManaType::White, 4)
        .build();
    let paladin = s.find_on_battlefield(P0, &FAMISHED_PALADIN).unwrap();
    let s = settle(&cast(
        &s,
        P1,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 24);
    assert!(s.object(paladin).unwrap().tapped);
}

// ----- Forerunner of the Legion -------------------------------------------

#[test]
fn forerunner_of_the_legion_searches_for_a_vampire_and_puts_it_on_top() {
    let s = Scenario::new()
        .hand(P0, &[FORERUNNER_OF_THE_LEGION])
        .library(P0, &[FOREST, ISLAND, EXULTANT_SKYMARCHER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORERUNNER_OF_THE_LEGION,
        vec![],
        Payment::from_pool(),
    ));
    // The "another Vampire" ability doesn't trigger for itself; the search
    // trigger is on the stack.
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let sky = find_in_library(&s, P0, &EXULTANT_SKYMARCHER).unwrap();
    let s = choose(&s, P0, vec![sky]);
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&EXULTANT_SKYMARCHER)
    );
}

#[test]
fn forerunner_of_the_legion_search_is_optional() {
    let s = Scenario::new()
        .hand(P0, &[FORERUNNER_OF_THE_LEGION])
        .library(P0, &[FOREST, EXULTANT_SKYMARCHER])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORERUNNER_OF_THE_LEGION,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.pending.is_none());
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&FOREST)
    );
}

#[test]
fn forerunner_of_the_legion_pumps_a_creature_when_another_vampire_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FORERUNNER_OF_THE_LEGION, GRIZZLY_BEARS])
        .hand(P0, &[EXULTANT_SKYMARCHER, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A non-Vampire entering doesn't trigger it.
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXULTANT_SKYMARCHER,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
}

#[test]
fn forerunner_of_the_legion_ignores_an_opponents_vampire() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORERUNNER_OF_THE_LEGION])
        .hand(P1, &[EXULTANT_SKYMARCHER])
        .mana(P1, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &EXULTANT_SKYMARCHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

// ----- Imperial Ceratops --------------------------------------------------

#[test]
fn imperial_ceratops_gains_two_life_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPERIAL_CERATOPS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ceratops = s.find_on_battlefield(P0, &IMPERIAL_CERATOPS).unwrap();
    let s = settle(&bolt(&s, Target::Object(ceratops)));
    assert_eq!(s.player(P0).life, 22);
}

/// Several sources dealing damage at the same time trigger enrage once.
#[test]
fn imperial_ceratops_triggers_once_for_simultaneous_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[IMPERIAL_CERATOPS])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let ceratops = s.find_on_battlefield(P0, &IMPERIAL_CERATOPS).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = act(&attack(&s, P0, &[ceratops], P1), GameAction::pass(P0));
    let s = to_declare_blockers(&s);
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bears,
                    attacker: ceratops,
                },
                BlockDeclaration {
                    blocker: lions,
                    attacker: ceratops,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        !s.stack.is_empty() || matches!(s.pending, Some(Decision::AssignCombatDamage { .. }))
    });
    let s = if let Some(d @ Decision::AssignCombatDamage { .. }) = s.pending.clone() {
        act(
            &s,
            GameAction::AssignCombatDamage {
                player: P0,
                assignment: default_damage_assignment(&d),
            },
        )
    } else {
        s
    };
    assert_eq!(s.stack.len(), 1, "one enrage trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Majestic Heliopterus -----------------------------------------------

#[test]
fn majestic_heliopterus_gives_another_dinosaur_flying() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MAJESTIC_HELIOPTERUS, RAPTOR_COMPANION, GRIZZLY_BEARS])
        .battlefield(P1, &[SUN_CRESTED_PTERODON])
        .build();
    let heli = s.find_on_battlefield(P0, &MAJESTIC_HELIOPTERUS).unwrap();
    let raptor = s.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ptero = s.find_on_battlefield(P1, &SUN_CRESTED_PTERODON).unwrap();
    assert!(s.has_keyword(heli, Keyword::Flying));
    let s = attack(&s, P0, &[heli], P1);
    for bad in [heli, bears, ptero] {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "{bad:?}");
    }
    assert!(!s.has_keyword(raptor, Keyword::Flying));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(raptor)]));
    assert!(s.has_keyword(raptor, Keyword::Flying));
    assert!(!s.has_keyword(bears, Keyword::Flying));
}

// ----- Martyr of Dusk -----------------------------------------------------

#[test]
fn martyr_of_dusk_leaves_a_lifelink_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[MARTYR_OF_DUSK])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let martyr = s.find_on_battlefield(P0, &MARTYR_OF_DUSK).unwrap();
    let s = settle(&bolt(&s, Target::Object(martyr)));
    let token = s.find_on_battlefield_named(P0, "Vampire Token").unwrap();
    assert!(s.object(token).unwrap().card.is_token);
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
    assert!(s.has_keyword(token, Keyword::Lifelink));
}

// ----- Paladin of Atonement -----------------------------------------------

#[test]
fn paladin_of_atonement_gains_life_equal_to_its_toughness_as_it_died() {
    for (counters, gained) in [(0, 1), (2, 3)] {
        let mut sc = Scenario::new()
            .battlefield(P0, &[PALADIN_OF_ATONEMENT])
            .hand(P0, &[LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 1);
        if counters > 0 {
            sc = sc.counters(
                P0,
                &PALADIN_OF_ATONEMENT,
                CounterKind::PlusOnePlusOne,
                counters,
            );
        }
        let s = sc.build();
        let paladin = s.find_on_battlefield(P0, &PALADIN_OF_ATONEMENT).unwrap();
        let s = settle(&bolt(&s, Target::Object(paladin)));
        assert!(s.find_on_battlefield(P0, &PALADIN_OF_ATONEMENT).is_none());
        assert_eq!(s.player(P0).life, 20 + gained, "{counters} counters");
    }
}

#[test]
fn paladin_of_atonement_grows_in_upkeeps_after_you_lost_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PALADIN_OF_ATONEMENT])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let paladin = s.find_on_battlefield(P0, &PALADIN_OF_ATONEMENT).unwrap();
    // Lose 3 life on turn 1 (the opponent's turn-2 upkeep sees it).
    let s = settle(&bolt(&s, Target::Player(P0)));
    assert_eq!(s.player(P0).life, 17);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(counters_on(&s, paladin), 1);
    // Turn 3's upkeep: no life was lost on turn 2.
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.stack.is_empty());
    assert_eq!(counters_on(&s, paladin), 1);
}

// ----- Pride of Conquerors ------------------------------------------------

#[test]
fn pride_of_conquerors_pumps_more_with_the_citys_blessing() {
    for (lands, bonus, blessing) in [(8, 2, true), (7, 1, false)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![PLAINS; lands])
            .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[PRIDE_OF_CONQUERORS])
            .mana(P0, ManaType::White, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &PRIDE_OF_CONQUERORS,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).citys_blessing, blessing, "{lands} lands");
        assert_eq!(s.power(bears), Some(2 + bonus), "{lands} lands");
        assert_eq!(s.toughness(bears), Some(2 + bonus));
        assert_eq!(s.power(giant), Some(3), "only your creatures");
    }
}

#[test]
fn pride_of_conquerors_doesnt_reach_creatures_that_arrive_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PRIDE_OF_CONQUERORS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIDE_OF_CONQUERORS,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    assert_eq!(s.power(lions), Some(2));
}

// ----- Radiant Destiny ----------------------------------------------------

#[test]
fn radiant_destiny_pumps_the_chosen_type_and_gives_vigilance_with_the_blessing() {
    for (extra, blessing) in [(7, true), (6, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[EXULTANT_SKYMARCHER, GRIZZLY_BEARS])
            .battlefield(P0, &vec![PLAINS; extra])
            .battlefield(P1, &[EXULTANT_SKYMARCHER])
            .hand(P0, &[RADIANT_DESTINY])
            .mana(P0, ManaType::White, 3)
            .build();
        let mine = s.find_on_battlefield(P0, &EXULTANT_SKYMARCHER).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let theirs = s.find_on_battlefield(P1, &EXULTANT_SKYMARCHER).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &RADIANT_DESTINY,
            vec![],
            Payment::from_pool(),
        ));
        enter_choice_for(&s, &RADIANT_DESTINY);
        let s = name(&s, P0, "Vampire");
        let s = settle(&s);
        assert_eq!(s.player(P0).citys_blessing, blessing);
        assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(4)));
        assert_eq!(s.has_keyword(mine, Keyword::Vigilance), blessing);
        assert_eq!(s.power(bears), Some(2));
        assert!(!s.has_keyword(bears, Keyword::Vigilance));
        assert_eq!(s.power(theirs), Some(2), "only your creatures");
        assert!(!s.has_keyword(theirs, Keyword::Vigilance));
    }
}

// ----- Sanguine Glorifier -------------------------------------------------

#[test]
fn sanguine_glorifier_puts_a_counter_on_another_vampire_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[EXULTANT_SKYMARCHER, GRIZZLY_BEARS])
        .battlefield(P1, &[FAMISHED_PALADIN])
        .hand(P0, &[SANGUINE_GLORIFIER])
        .mana(P0, ManaType::White, 4)
        .build();
    let sky = s.find_on_battlefield(P0, &EXULTANT_SKYMARCHER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &FAMISHED_PALADIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SANGUINE_GLORIFIER,
        vec![],
        Payment::from_pool(),
    ));
    let glorifier = s.find_on_battlefield(P0, &SANGUINE_GLORIFIER).unwrap();
    for bad in [bears, theirs, glorifier] {
        let r = apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(bad)],
            },
            &ApplyFlags::NONE,
        );
        assert!(r.is_err(), "{bad:?}");
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(sky)]));
    assert_eq!(counters_on(&s, sky), 1);
    assert_eq!(counters_on(&s, glorifier), 0);
}

// ----- Skymarcher Aspirant ------------------------------------------------

#[test]
fn skymarcher_aspirant_flies_with_the_citys_blessing() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYMARCHER_ASPIRANT])
        .battlefield(P0, &[PLAINS; 8])
        .hand(P0, &[PLAINS])
        .build();
    let aspirant = s.find_on_battlefield(P0, &SKYMARCHER_ASPIRANT).unwrap();
    assert!(!s.has_keyword(aspirant, Keyword::Flying));
    let s = play_land(&s, P0, &PLAINS);
    assert!(s.player(P0).citys_blessing);
    assert!(s.has_keyword(aspirant, Keyword::Flying));
    assert_eq!(
        (s.power(aspirant), s.toughness(aspirant)),
        (Some(2), Some(1))
    );
}

#[test]
fn skymarcher_aspirant_doesnt_fly_without_the_blessing() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYMARCHER_ASPIRANT])
        .battlefield(P0, &[PLAINS; 7])
        .hand(P0, &[PLAINS])
        .build();
    let aspirant = s.find_on_battlefield(P0, &SKYMARCHER_ASPIRANT).unwrap();
    let s = play_land(&s, P0, &PLAINS);
    assert!(!s.player(P0).citys_blessing, "nine permanents");
    assert!(!s.has_keyword(aspirant, Keyword::Flying));
}

// ----- Slaughter the Strong -----------------------------------------------

#[test]
fn slaughter_the_strong_lets_each_player_keep_total_power_four() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, HILL_GIANT])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .hand(P0, &[SLAUGHTER_THE_STRONG])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let theirs = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SLAUGHTER_THE_STRONG,
        vec![],
        Payment::from_pool(),
    ));
    // Total power 2 + 2 + 3 = 7 is too much.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears, lions, giant],
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears, lions]);
    let s = choose(&s, P1, vec![theirs]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.object(giant).is_none_or(|o| o.zone != Zone::Battlefield));
    assert!(
        s.object(theirs)
            .is_some_and(|o| o.zone == Zone::Battlefield)
    );
    assert!(s.object(angel).is_none_or(|o| o.zone != Zone::Battlefield));
}

// ----- Snubhorn Sentry ----------------------------------------------------

#[test]
fn snubhorn_sentry_gets_plus_three_power_with_the_citys_blessing() {
    for (others, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SNUBHORN_SENTRY])
            .battlefield(P0, &vec![PLAINS; others])
            .hand(P0, &[PLAINS])
            .build();
        let sentry = s.find_on_battlefield(P0, &SNUBHORN_SENTRY).unwrap();
        assert_eq!((s.power(sentry), s.toughness(sentry)), (Some(0), Some(3)));
        let s = play_land(&s, P0, &PLAINS);
        assert_eq!(s.player(P0).citys_blessing, blessing);
        let power = if blessing { 3 } else { 0 };
        assert_eq!(
            (s.power(sentry), s.toughness(sentry)),
            (Some(power), Some(3))
        );
    }
}

// ----- Sphinx's Decree ----------------------------------------------------

#[test]
fn sphinxs_decree_stops_instants_and_sorceries_only_in_their_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[SPHINXS_DECREE, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, HILL_GIANT])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let s = resolve_top(&cast(&s, P0, &SPHINXS_DECREE, vec![], Payment::from_pool()));
    // Your own spells are unaffected.
    assert!(
        s.find_in_hand(P0, &LIGHTNING_BOLT).is_some(),
        "still in hand"
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.oracle_id == Some(MOUNTAIN))
        .map(|o| o.id)
        .collect();
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1])
        )
        .is_err(),
        "no instants during their next turn"
    );
    // Other spells are fine.
    assert!(try_cast(&s, P1, &HILL_GIANT, vec![], Payment::tap(&mountains[1..5])).is_ok());
    // And it's over after that turn.
    let s = advance_until(&s, |s| {
        s.turn.number == 4 && s.turn.step == Step::PrecombatMain
    });
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::tap(&mountains[..1])
        )
        .is_ok()
    );
}

// ----- Squire's Devotion --------------------------------------------------

#[test]
fn squires_devotion_pumps_the_creature_and_makes_a_lifelink_vampire() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SQUIRES_DEVOTION])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SQUIRES_DEVOTION,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let token = s.find_on_battlefield_named(P0, "Vampire Token").unwrap();
    assert!(s.has_keyword(token, Keyword::Lifelink));
    assert_eq!((s.power(token), s.toughness(token)), (Some(1), Some(1)));
}

#[test]
fn squires_devotion_needs_a_creature_to_enchant() {
    let s = Scenario::new()
        .hand(P0, &[SQUIRES_DEVOTION])
        .mana(P0, ManaType::White, 3)
        .build();
    assert!(try_cast(&s, P0, &SQUIRES_DEVOTION, vec![], Payment::from_pool()).is_err());
}

// ----- Sun-Crested Pterodon -----------------------------------------------

#[test]
fn sun_crested_pterodon_has_vigilance_with_another_dinosaur() {
    let alone = Scenario::new()
        .battlefield(P0, &[SUN_CRESTED_PTERODON, GRIZZLY_BEARS])
        .battlefield(P1, &[RAPTOR_COMPANION])
        .build();
    let ptero = alone
        .find_on_battlefield(P0, &SUN_CRESTED_PTERODON)
        .unwrap();
    assert!(alone.has_keyword(ptero, Keyword::Flying));
    assert!(
        !alone.has_keyword(ptero, Keyword::Vigilance),
        "an opponent's Dinosaur doesn't count"
    );
    let with = Scenario::new()
        .battlefield(P0, &[SUN_CRESTED_PTERODON, RAPTOR_COMPANION])
        .build();
    let ptero = with.find_on_battlefield(P0, &SUN_CRESTED_PTERODON).unwrap();
    assert!(with.has_keyword(ptero, Keyword::Vigilance));
    let raptor = with.find_on_battlefield(P0, &RAPTOR_COMPANION).unwrap();
    assert!(!with.has_keyword(raptor, Keyword::Vigilance));
    let two = Scenario::new()
        .battlefield(P0, &[SUN_CRESTED_PTERODON, SUN_CRESTED_PTERODON])
        .build();
    for id in two
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        assert!(two.has_keyword(id, Keyword::Vigilance));
    }
}

// ----- Temple Altisaur ----------------------------------------------------

#[test]
fn temple_altisaur_prevents_all_but_one_damage_to_other_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMPLE_ALTISAUR, SUN_CRESTED_PTERODON, GRIZZLY_BEARS])
        .battlefield(P1, &[SUN_CRESTED_PTERODON])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let altisaur = s.find_on_battlefield(P0, &TEMPLE_ALTISAUR).unwrap();
    let mine = s.find_on_battlefield(P0, &SUN_CRESTED_PTERODON).unwrap();
    let theirs = s.find_on_battlefield(P1, &SUN_CRESTED_PTERODON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&bolt(&s, Target::Object(mine)));
    assert_eq!(s.object(mine).unwrap().damage, 1);
    let s = settle(&bolt(&s, Target::Object(theirs)));
    assert_eq!(s.object(theirs).unwrap().damage, 3, "not yours");
    let s = settle(&bolt(&s, Target::Object(altisaur)));
    assert_eq!(s.object(altisaur).unwrap().damage, 3, "not itself");
    assert!(bears != altisaur);
}

#[test]
fn temple_altisaur_twice_still_leaves_one_damage() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[TEMPLE_ALTISAUR, TEMPLE_ALTISAUR, SUN_CRESTED_PTERODON],
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let ptero = s.find_on_battlefield(P0, &SUN_CRESTED_PTERODON).unwrap();
    let s = settle(&bolt(&s, Target::Object(ptero)));
    assert_eq!(s.object(ptero).unwrap().damage, 1);
}

// ----- Trapjaw Tyrant -----------------------------------------------------

#[test]
fn trapjaw_tyrant_exiles_a_creature_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAPJAW_TYRANT, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let tyrant = s.find_on_battlefield(P0, &TRAPJAW_TYRANT).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = settle(&bolt(&s, Target::Object(tyrant)));
    let bad = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(lions)],
        },
        &ApplyFlags::NONE,
    );
    assert!(bad.is_err(), "an opponent's creature");
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    // A second bolt kills the damaged Tyrant (the exile ends).
    let s = settle(&bolt(&s, Target::Object(tyrant)));
    assert!(s.find_on_battlefield(P0, &TRAPJAW_TYRANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

#[test]
fn trapjaw_tyrant_gone_before_its_trigger_resolves_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[TRAPJAW_TYRANT])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let tyrant = s.find_on_battlefield(P0, &TRAPJAW_TYRANT).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&bolt(&s, Target::Object(tyrant)));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    // In response, finish the Tyrant off.
    let s = bolt(&s, Target::Object(tyrant));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &TRAPJAW_TYRANT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    assert!(
        !s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.oracle_id == Some(HILL_GIANT))),
        "not exiled"
    );
}

/// Ruling: if Bishop of Binding leaves before its enters trigger resolves,
/// the target creature isn't exiled.
#[test]
fn bishop_of_binding_that_left_before_the_trigger_resolves_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[BISHOP_OF_BINDING, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BISHOP_OF_BINDING,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let bishop = s.find_on_battlefield(P0, &BISHOP_OF_BINDING).unwrap();
    let s = settle(&bolt(&s, Target::Object(bishop)));
    assert!(s.find_on_battlefield(P0, &BISHOP_OF_BINDING).is_none());
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.object(bears).is_some_and(|o| o.zone == Zone::Battlefield));
}

/// A toughness below 0 gains no life (and doesn't lose any).
#[test]
fn paladin_of_atonement_with_negative_toughness_gains_no_life() {
    let s = Scenario::new()
        .battlefield(P0, &[PALADIN_OF_ATONEMENT])
        .attached(P0, &DEAD_WEIGHT, P0, &PALADIN_OF_ATONEMENT)
        .build();
    let s = settle(&act(&s, GameAction::pass(P0)));
    assert!(s.find_on_battlefield(P0, &PALADIN_OF_ATONEMENT).is_none());
    assert!(s.find_in_graveyard(P0, &PALADIN_OF_ATONEMENT).is_some());
    assert_eq!(s.player(P0).life, 20);
}
