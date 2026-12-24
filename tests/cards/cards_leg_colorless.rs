//! Behaviour tests for the colorless Legends (LEG) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Forethought Amulet: 3 or more damage from an instant or sorcery becomes
/// 2; 2 stays 2, and other sources aren't affected.
#[test]
fn forethought_amulet_lowers_spell_damage() {
    let life_after = |card: &OracleId| {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FORETHOUGHT_AMULET])
            .hand(P1, std::slice::from_ref(card))
            .mana(P1, ManaType::Red, 1)
            .build();
        resolve_top(&cast(
            &s,
            P1,
            card,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ))
        .player(P0)
        .life
    };
    assert_eq!(life_after(&LIGHTNING_BOLT), 18);
    assert_eq!(life_after(&SHOCK), 18);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORETHOUGHT_AMULET])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = attack(&to_declare_attackers(&s), P1, &[giant], P0);
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P0).life, 17);
}

/// Forethought Amulet is sacrificed unless its controller pays {3}.
#[test]
fn forethought_amulet_upkeep() {
    let s = Scenario::new()
        .step(Step::Untap)
        .turn(3)
        .battlefield(P0, &[FORETHOUGHT_AMULET])
        .unknown_library(P0, 3)
        .build();
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = if s.pending.is_some() && s.find_on_battlefield(P0, &FORETHOUGHT_AMULET).is_some() {
        pay(&s, P0, None)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &FORETHOUGHT_AMULET).is_none());
}

#[test]
fn sword_of_the_ages_throws_the_army() {
    let s = Scenario::new()
        .battlefield(P0, &[SWORD_OF_THE_AGES, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let sword = bf(&s, P0, &SWORD_OF_THE_AGES);
    let i = ability_index(&s, sword, "any number of creatures");
    let payment = Payment {
        additional: vec![
            AdditionalCost::Sacrifice(bf(&s, P0, &GRIZZLY_BEARS)),
            AdditionalCost::Sacrifice(bf(&s, P0, &HILL_GIANT)),
        ],
        ..Payment::default()
    };
    let s = activate(&s, P0, sword, i, vec![Target::Player(P1)], payment).unwrap();
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 15);
    assert_eq!(exiled_owned_by(&s, P0).len(), 3);
}

#[test]
fn knowledge_vault_gives_its_cards_or_loses_them() {
    let s = Scenario::new()
        .hand(P0, &[DISENCHANT, FOREST])
        .battlefield(P0, &[KNOWLEDGE_VAULT])
        .library(P0, &[SHOCK])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &KNOWLEDGE_VAULT, "face down", vec![]).unwrap());
    assert_eq!(exiled_owned_by(&s, P0).len(), 1);
    let opened =
        resolve_stack(&use_ability(&s, P0, &KNOWLEDGE_VAULT, "Sacrifice this", vec![]).unwrap());
    assert_eq!(opened.player(P0).hand.len(), 1);
    assert!(opened.find_in_hand(P0, &SHOCK).is_some());
    let vault = vec![Target::Object(bf(&s, P0, &KNOWLEDGE_VAULT))];
    let lost = resolve_stack(&cast(&s, P0, &DISENCHANT, vault, Payment::from_pool()));
    assert!(lost.find_in_graveyard(P0, &SHOCK).is_some());
}

#[test]
fn triassic_egg_needs_two_hatchling_counters() {
    for (counters, able) in [(1, false), (2, true)] {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[TRIASSIC_EGG])
            .counters(
                P0,
                &TRIASSIC_EGG,
                CounterKind::Named("hatchling".into()),
                counters,
            )
            .graveyard(P0, &[CRAW_WURM])
            .build();
        let egg = bf(&s, P0, &TRIASSIC_EGG);
        let i = ability_index(&s, egg, "Choose one");
        let wurm = vec![Target::Object(s.find_in_graveyard(P0, &CRAW_WURM).unwrap())];
        let hatch = GameAction::activate(P0, egg, i)
            .mode(1)
            .targets(wurm)
            .build();
        let hatched = apply(&s, hatch, &ApplyFlags::NONE);
        assert_eq!(hatched.is_ok(), able);
        if let Ok(s) = hatched {
            assert!(
                resolve_top(&s)
                    .find_on_battlefield(P0, &CRAW_WURM)
                    .is_some()
            );
        }
    }
}

#[test]
fn voodoo_doll_costs_twice_its_pins() {
    let pin = || CounterKind::Named("pin".into());
    let doll = |mana| {
        let s = Scenario::new()
            .battlefield(P0, &[VOODOO_DOLL])
            .counters(P0, &VOODOO_DOLL, pin(), 3)
            .mana(P0, ManaType::Red, mana)
            .build();
        let doll = bf(&s, P0, &VOODOO_DOLL);
        let i = ability_index(&s, doll, "to any target");
        activate_x(
            &s,
            P0,
            doll,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            3,
        )
    };
    assert!(doll(5).is_err());
    assert_eq!(resolve_top(&doll(6).unwrap()).player(P1).life, 17);
    // Left untapped, it breaks and burns its controller.
    let s = Scenario::new()
        .battlefield(P0, &[VOODOO_DOLL])
        .counters(P0, &VOODOO_DOLL, pin(), 3)
        .build();
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).life, 17);
    assert!(s.find_on_battlefield(P0, &VOODOO_DOLL).is_none());
}

/// Mana of any type for one spell's mana cost, only when it's needed.
#[test]
fn north_star_covers_one_spell() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, SHOCK, TERROR])
        .battlefield(P0, &[NORTH_STAR])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let star = use_ability(&s, P0, &NORTH_STAR, "spend mana as though", vec![]).unwrap();
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 4)
        .add_to(&resolve_top(&star));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let shock = try_cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(shock.is_err());
}

/// Damage from a spell that targets it is prevented only beside another
/// creature.
#[test]
fn bronze_horse_shrugs_off_spells_beside_another_creature() {
    for (friends, damage) in [(vec![GRIZZLY_BEARS], 0), (vec![], 2)] {
        let s = Scenario::new()
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[BRONZE_HORSE])
            .battlefield(P0, &friends)
            .mana(P0, ManaType::Red, 1)
            .build();
        let horse = bf(&s, P0, &BRONZE_HORSE);
        let shock = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Object(horse)],
            Payment::from_pool(),
        );
        assert_eq!(resolve_top(&shock).object(horse).unwrap().damage, damage);
    }
}

#[test]
fn nova_pentacle_sends_damage_to_the_opponents_choice() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SHOCK])
        .battlefield(P0, &[NOVA_PENTACLE, HILL_GIANT])
        .battlefield(P1, &[CRAW_WURM])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    let shock = spell_at(&s, 0);
    let s = use_ability(&s, P0, &NOVA_PENTACLE, "source of your choice", vec![]).unwrap();
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = resolve_top(&choose_offered(&s, P1, Target::Object(giant)));
    let s = resolve_top(&choose(&s, P0, vec![shock]));
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(giant).unwrap().damage, 2);
}

#[test]
fn life_matrix_leaves_a_creature_a_regeneration() {
    let s = at_upkeep_of(
        Scenario::new()
            .battlefield(P0, &[LIFE_MATRIX, FOREST, FOREST, FOREST, FOREST])
            .battlefield(P1, &[GRIZZLY_BEARS]),
        P0,
    );
    let matrix = bf(&s, P0, &LIFE_MATRIX);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forests: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&FOREST))
        .map(|o| o.id)
        .collect();
    let i = ability_index(&s, matrix, "matrix counter");
    let target = vec![Target::Object(bears)];
    let s = resolve_top(&activate(&s, P0, matrix, i, target, Payment::tap(&forests)).unwrap());
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&use_ability(&s, P1, &GRIZZLY_BEARS, "Regenerate", vec![]).unwrap());
    let matrix = CounterKind::Named("matrix".into());
    assert_eq!(s.object(bears).unwrap().counter(&matrix), 0);
}

#[test]
fn alchors_tomb_recolors_for_good() {
    let s = Scenario::new()
        .battlefield(P0, &[ALCHORS_TOMB, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = use_ability(
        &s,
        P0,
        &ALCHORS_TOMB,
        "color of your choice",
        vec![Target::Object(bears)],
    )
    .unwrap();
    let s = option(&resolve_top(&s), P0, 3);
    assert_eq!(s.characteristics(bears).unwrap().colors, vec![Color::Red]);
}
