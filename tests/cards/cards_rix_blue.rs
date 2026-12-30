//! Rivals of Ixalan (RIX): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn secrets_of_the_golden_city_draws_three_with_the_blessing() {
    for (lands, drawn) in [(10, 3), (9, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![ISLAND; lands])
            .hand(P0, &[SECRETS_OF_THE_GOLDEN_CITY])
            .mana(P0, ManaType::Blue, 3)
            .unknown_library(P0, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SECRETS_OF_THE_GOLDEN_CITY,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), drawn, "{lands} lands");
        assert_eq!(s.player(P0).citys_blessing, lands >= 10);
    }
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

fn in_exile(s: &GameState, card: &OracleId) -> bool {
    s.exile.iter().any(|id| {
        s.object(*id)
            .is_some_and(|o| o.card.oracle_id.as_ref() == Some(card))
    })
}

// ----- Admiral's Order ----------------------------------------------------

#[test]
fn admirals_order_counters_a_spell_and_costs_u_after_attacking() {
    for (attacked, mana_u, ok) in [(true, 1, true), (false, 1, false), (false, 3, true)] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[GRIZZLY_BEARS, ADMIRALS_ORDER])
            .mana(P0, ManaType::Green, 2)
            .mana(P0, ManaType::Blue, mana_u)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let payment = Payment {
            alternative: attacked.then_some(AlternativeCost::Printed),
            ..Payment::from_pool()
        };
        let r = try_cast(
            &s,
            P0,
            &ADMIRALS_ORDER,
            vec![Target::Object(bears)],
            payment,
        );
        assert_eq!(r.is_ok(), ok, "attacked {attacked}, {mana_u} blue");
        if let Ok(s) = r {
            let s = settle(&s);
            assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
            assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
        }
    }
}

// ----- Aquatic Incursion --------------------------------------------------

#[test]
fn aquatic_incursion_makes_two_hexproof_merfolk_and_makes_one_unblockable() {
    let s = Scenario::new()
        .hand(P0, &[AQUATIC_INCURSION])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &AQUATIC_INCURSION,
        vec![],
        Payment::from_pool(),
    ));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Merfolk Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(s.has_keyword(tokens[0], Keyword::Hexproof));
    let incursion = s.find_on_battlefield(P0, &AQUATIC_INCURSION).unwrap();
    let i = ability_index(&s, incursion, "can't be blocked");
    // Only a Merfolk is a legal target.
    assert!(
        activate(
            &s,
            P0,
            incursion,
            i,
            vec![Target::Object(incursion)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            incursion,
            i,
            vec![Target::Object(tokens[0])],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let _ = s;
}

#[test]
fn aquatic_incursion_unblockable_merfolk_cant_be_blocked() {
    let s = Scenario::new()
        .battlefield(P0, &[AQUATIC_INCURSION, SWORN_GUARDIAN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let incursion = s.find_on_battlefield(P0, &AQUATIC_INCURSION).unwrap();
    let guardian = s.find_on_battlefield(P0, &SWORN_GUARDIAN).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, incursion, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            incursion,
            i,
            vec![Target::Object(guardian)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&attack(&s, P0, &[guardian], P1), GameAction::pass(P0));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: guardian,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

// ----- Crashing Tide ------------------------------------------------------

#[test]
fn crashing_tide_bounces_draws_and_has_flash_with_a_merfolk() {
    let build = |merfolk: bool| {
        let mut sc = Scenario::new()
            .step(Step::BeginningOfCombat)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[CRASHING_TIDE])
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, 3);
        if merfolk {
            sc = sc.battlefield(P0, &[SWORN_GUARDIAN]);
        }
        sc.build()
    };
    let s = build(false);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &CRASHING_TIDE,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "sorcery speed without a Merfolk"
    );
    let s = build(true);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRASHING_TIDE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Curious Obsession --------------------------------------------------

#[test]
fn curious_obsession_pumps_and_may_draw_on_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &CURIOUS_OBSESSION, P0, &GRIZZLY_BEARS)
        .library(P0, &[FOREST, FOREST])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(3), Some(3)));
    let s = hit_unblocked(&s, bears);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn curious_obsession_is_sacrificed_unless_a_creature_attacked() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &CURIOUS_OBSESSION, P0, &GRIZZLY_BEARS)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::End && !s.stack.is_empty() || s.turn.step == Step::End
        });
        let s = settle(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &CURIOUS_OBSESSION).is_some(),
            attacked,
            "attacked {attacked}"
        );
    }
}

// ----- Deadeye Rig-Hauler -------------------------------------------------

#[test]
fn deadeye_rig_hauler_bounces_a_creature_only_after_attacking() {
    for attacked in [true, false] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[DEADEYE_RIG_HAULER])
            .mana(P0, ManaType::Blue, 4)
            .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DEADEYE_RIG_HAULER,
            vec![],
            Payment::from_pool(),
        ));
        if !attacked {
            assert!(s.stack.is_empty() && s.pending.is_none(), "no trigger");
            continue;
        }
        let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
        let s = option(&resolve_top(&s), P0, 1);
        assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    }
}

#[test]
fn deadeye_rig_hauler_bounce_is_optional() {
    let s = Scenario::new()
        .attacked_this_turn(true)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[DEADEYE_RIG_HAULER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEADEYE_RIG_HAULER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = option(&resolve_top(&s), P0, 0);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Expel from Orazca --------------------------------------------------

#[test]
fn expel_from_orazca_bounces_or_with_the_blessing_may_tuck() {
    let build = |lands: usize| {
        Scenario::new()
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P0, &vec![ISLAND; lands])
            .hand(P0, &[EXPEL_FROM_ORAZCA])
            .mana(P0, ManaType::Blue, 2)
            .build()
    };
    // Nine permanents: just a bounce, no choice.
    let s = build(9);
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &EXPEL_FROM_ORAZCA,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    // Ten permanents (the target counts): the controller chooses.
    for (choice, in_hand) in [(0, true), (1, false)] {
        let s = build(10);
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &EXPEL_FROM_ORAZCA,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(s.player(P0).citys_blessing);
        let s = settle(&option(&s, P0, choice));
        assert_eq!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some(), in_hand);
        let top = s.player(P1).library.first().copied();
        assert_eq!(
            top.is_some_and(
                |id| s.object(id).unwrap().card.oracle_id.as_ref() == Some(&GRIZZLY_BEARS)
            ),
            !in_hand
        );
    }
}

#[test]
fn expel_from_orazca_cant_target_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[EXPEL_FROM_ORAZCA])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXPEL_FROM_ORAZCA,
            vec![Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Flood of Recollection ----------------------------------------------

#[test]
fn flood_of_recollection_returns_an_instant_or_sorcery_and_exiles_itself() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P0, &[FLOOD_OF_RECOLLECTION])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &FLOOD_OF_RECOLLECTION,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &FLOOD_OF_RECOLLECTION,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(in_exile(&s, &FLOOD_OF_RECOLLECTION));
    assert!(s.find_in_graveyard(P0, &FLOOD_OF_RECOLLECTION).is_none());
}

// ----- Hornswoggle --------------------------------------------------------

#[test]
fn hornswoggle_counters_a_creature_spell_and_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, HORNSWOGGLE])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &HORNSWOGGLE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn hornswoggle_refuses_noncreature_spells_and_cant_counter_nezahal() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, HORNSWOGGLE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = spell_at(&s, 0);
    assert!(
        try_cast(
            &s,
            P0,
            &HORNSWOGGLE,
            vec![Target::Object(spell)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[NEZAHAL_PRIMAL_TIDE, HORNSWOGGLE])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let s = cast(&s, P0, &NEZAHAL_PRIMAL_TIDE, vec![], Payment::from_pool());
    let spell = spell_at(&s, 0);
    let s = settle(&cast(
        &s,
        P0,
        &HORNSWOGGLE,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &NEZAHAL_PRIMAL_TIDE).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

// ----- Induced Amnesia ----------------------------------------------------

#[test]
fn induced_amnesia_swaps_a_hand_and_returns_the_exiled_cards_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[INDUCED_AMNESIA])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN])
        .hand(P0, &[DISENCHANT])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INDUCED_AMNESIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).hand.len(), 2);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
    let amnesia = s.find_on_battlefield(P0, &INDUCED_AMNESIA).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(amnesia)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert_eq!(s.player(P1).hand.len(), 4);
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
}

// ----- Kumena's Awakening -------------------------------------------------

#[test]
fn kumenas_awakening_draws_for_everyone_or_only_you_with_the_blessing() {
    for (others, only_you) in [(9, true), (3, false)] {
        let s = Scenario::new()
            .step(Step::End)
            .active_player(P1)
            .battlefield(P0, &[KUMENAS_AWAKENING])
            .battlefield(P0, &vec![ISLAND; others])
            .unknown_library(P0, 8)
            .unknown_library(P1, 8)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let (h0, h1) = (s.player(P0).hand.len(), s.player(P1).hand.len());
        let s = settle(&s);
        assert!(s.player(P0).hand.len() == h0 + 1);
        assert_eq!(
            s.player(P1).hand.len(),
            h1 + usize::from(!only_you),
            "{others}"
        );
        assert_eq!(s.player(P0).citys_blessing, only_you);
    }
}

// ----- Nezahal, Primal Tide -----------------------------------------------

#[test]
fn nezahal_draws_on_opponents_noncreature_spells_only() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[NEZAHAL_PRIMAL_TIDE])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .unknown_library(P0, 5)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger for a creature spell");
    let s = settle(&s);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "trigger above the spell");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn nezahal_discards_three_to_blink_tapped_at_the_next_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[NEZAHAL_PRIMAL_TIDE])
        .hand(P0, &[FOREST, ISLAND, MOUNTAIN])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let nezahal = s.find_on_battlefield(P0, &NEZAHAL_PRIMAL_TIDE).unwrap();
    let i = ability_index(&s, nezahal, "Exile Nezahal");
    let cards: Vec<ObjectId> = s.player(P0).hand.to_vec();
    let pay = Payment {
        additional: cards.iter().map(|c| AdditionalCost::Discard(*c)).collect(),
        ..Payment::default()
    };
    let s = activate(&s, P0, nezahal, i, vec![], pay).unwrap();
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &NEZAHAL_PRIMAL_TIDE).is_none());
    assert!(in_exile(&s, &NEZAHAL_PRIMAL_TIDE));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    let back = s.find_on_battlefield(P0, &NEZAHAL_PRIMAL_TIDE).unwrap();
    assert!(s.object(back).unwrap().tapped);
}

// ----- Release to the Wind ------------------------------------------------

#[test]
fn release_to_the_wind_lets_the_owner_cast_the_card_for_free() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RELEASE_TO_THE_WIND])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELEASE_TO_THE_WIND,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    let card = exiled(&s, &HILL_GIANT);
    // The controller of the spell may not cast it: its owner may.
    let free = || Payment {
        alternative: Some(AlternativeCost::WithoutPayingManaCost),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, card, vec![], free()).is_err());
}

#[test]
fn release_to_the_wind_owner_casts_it_on_their_turn() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[RELEASE_TO_THE_WIND])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RELEASE_TO_THE_WIND,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let card = exiled(&s, &HILL_GIANT);
    let s = resolve_top(
        &cast_from(
            &s,
            P1,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::WithoutPayingManaCost),
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

// ----- River Darter -------------------------------------------------------

#[test]
fn river_darter_cant_be_blocked_by_dinosaurs() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RIVER_DARTER])
        .battlefield(P1, &[RAPTOR_COMPANION, GRIZZLY_BEARS])
        .build();
    let darter = s.find_on_battlefield(P0, &RIVER_DARTER).unwrap();
    let raptor = s.find_on_battlefield(P1, &RAPTOR_COMPANION).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = act(&attack(&s, P0, &[darter], P1), GameAction::pass(P0));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |b| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: darter,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(raptor).is_err());
    assert!(blocks(bears).is_ok());
}

// ----- Riverwise Augur ----------------------------------------------------

#[test]
fn riverwise_augur_draws_three_and_puts_two_back() {
    let s = Scenario::new()
        .hand(P0, &[RIVERWISE_AUGUR])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RIVERWISE_AUGUR,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 3);
    let two: Vec<ObjectId> = s.player(P0).hand.iter().copied().take(2).collect();
    let s = choose(&s, P0, two);
    let cards = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => cards.clone(),
        other => panic!("expected an ordering, got {other:?}"),
    };
    let (a, b) = (cards[0], cards[1]);
    let oracle = |s: &GameState, id: ObjectId| s.object(id).unwrap().card.oracle_id.clone();
    let (oa, ob) = (oracle(&s, a), oracle(&s, b));
    let s = choose(&s, P0, vec![b, a]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).library.len(), 3);
    // The first one listed ends up on top.
    let lib = &s.player(P0).library;
    assert_eq!(oracle(&s, lib[0]), ob);
    assert_eq!(oracle(&s, lib[1]), oa);
}

// ----- Sea Legs -----------------------------------------------------------

#[test]
fn sea_legs_helps_pirates_and_shrinks_everyone_else() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, WARKITE_MARAUDER])
        .attached(P0, &SEA_LEGS, P0, &GRIZZLY_BEARS)
        .attached(P0, &SEA_LEGS, P0, &WARKITE_MARAUDER)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let pirate = s.find_on_battlefield(P0, &WARKITE_MARAUDER).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(0), Some(2)));
    assert_eq!((s.power(pirate), s.toughness(pirate)), (Some(2), Some(3)));
}

#[test]
fn sea_legs_has_flash() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[SEA_LEGS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEA_LEGS,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_ok()
    );
}

// ----- Seafloor Oracle ----------------------------------------------------

#[test]
fn seafloor_oracle_draws_for_each_merfolk_that_connects() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAFLOOR_ORACLE, SWORN_GUARDIAN, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let oracle = s.find_on_battlefield(P0, &SEAFLOOR_ORACLE).unwrap();
    let guardian = s.find_on_battlefield(P0, &SWORN_GUARDIAN).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[oracle, guardian, bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "one trigger per Merfolk, none for Bears");
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- Silvergill Adept ---------------------------------------------------

#[test]
fn silvergill_adept_reveals_a_merfolk_or_pays_three_more() {
    let build = |hand: &[OracleId], blue: u32| {
        Scenario::new()
            .hand(P0, &[SILVERGILL_ADEPT])
            .hand(P0, hand)
            .library(P0, &[FOREST])
            .mana(P0, ManaType::Blue, blue)
            .build()
    };
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    let s = build(&[], 5);
    assert!(
        try_cast(
            &s,
            P0,
            &SILVERGILL_ADEPT,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_ok()
    );
    let s = build(&[], 4);
    assert!(
        try_cast(
            &s,
            P0,
            &SILVERGILL_ADEPT,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_err()
    );
    let s = build(&[SWORN_GUARDIAN, GRIZZLY_BEARS], 2);
    let guardian = s.find_in_hand(P0, &SWORN_GUARDIAN).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SILVERGILL_ADEPT,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(bears)
            ])
        )
        .is_err(),
        "not a Merfolk"
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &SILVERGILL_ADEPT,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(guardian),
            ]),
        )
        .unwrap(),
    );
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SILVERGILL_ADEPT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew a card");
}

// ----- Siren Reaver -------------------------------------------------------

#[test]
fn siren_reaver_costs_one_less_after_attacking() {
    for (attacked, blue, ok) in [
        (true, 3, true),
        (true, 2, false),
        (false, 3, false),
        (false, 4, true),
    ] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[SIREN_REAVER])
            .mana(P0, ManaType::Blue, blue)
            .build();
        let r = try_cast(&s, P0, &SIREN_REAVER, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), ok, "attacked {attacked}, {blue} mana");
    }
    let s = Scenario::new().battlefield(P0, &[SIREN_REAVER]).build();
    let id = s.find_on_battlefield(P0, &SIREN_REAVER).unwrap();
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Slippery Scoundrel -------------------------------------------------

#[test]
fn slippery_scoundrel_gets_hexproof_and_unblockable_with_the_blessing() {
    for (others, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SLIPPERY_SCOUNDREL])
            .battlefield(P0, &vec![ISLAND; others])
            .hand(P0, &[ISLAND])
            .build();
        let me = s.find_on_battlefield(P0, &SLIPPERY_SCOUNDREL).unwrap();
        let s = play_land(&s, P0, &ISLAND);
        assert_eq!(s.player(P0).citys_blessing, blessing);
        assert_eq!(s.has_keyword(me, Keyword::Hexproof), blessing);
    }
}

#[test]
fn slippery_scoundrel_cant_be_blocked_with_the_blessing() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SLIPPERY_SCOUNDREL])
        .battlefield(P0, &[ISLAND; 9])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let me = s.find_on_battlefield(P0, &SLIPPERY_SCOUNDREL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    // Ascend is a static: any action gives the blessing.
    let s = act(&attack(&s, P0, &[me], P1), GameAction::pass(P0));
    assert!(s.player(P0).citys_blessing);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: me,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

// ----- Soul of the Rapids / Sworn Guardian --------------------------------

#[test]
fn soul_of_the_rapids_flies_and_has_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[SOUL_OF_THE_RAPIDS, SWORN_GUARDIAN])
        .build();
    let soul = s.find_on_battlefield(P0, &SOUL_OF_THE_RAPIDS).unwrap();
    assert!(s.has_keyword(soul, Keyword::Flying));
    assert!(s.has_keyword(soul, Keyword::Hexproof));
    let g = s.find_on_battlefield(P0, &SWORN_GUARDIAN).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(1), Some(3)));
}

// ----- Spire Winder -------------------------------------------------------

#[test]
fn spire_winder_grows_with_the_citys_blessing() {
    for (others, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[SPIRE_WINDER])
            .battlefield(P0, &vec![ISLAND; others])
            .hand(P0, &[ISLAND])
            .build();
        let me = s.find_on_battlefield(P0, &SPIRE_WINDER).unwrap();
        assert!(s.has_keyword(me, Keyword::Flying));
        let s = play_land(&s, P0, &ISLAND);
        let (p, t) = if blessing { (3, 4) } else { (2, 3) };
        assert_eq!((s.power(me), s.toughness(me)), (Some(p), Some(t)));
    }
}

// ----- Warkite Marauder ---------------------------------------------------

#[test]
fn warkite_marauder_shrinks_a_defending_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WARKITE_MARAUDER, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let marauder = s.find_on_battlefield(P0, &WARKITE_MARAUDER).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(marauder, Keyword::Flying));
    let s = attack(&s, P0, &[marauder], P1);
    assert!(
        refused_targets(&s, Target::Object(mine)),
        "defending player's"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(1)));
    assert!(!s.has_keyword(angel, Keyword::Flying));
    assert!(!s.has_keyword(angel, Keyword::Vigilance));
}

/// Timestream Navigator: only with the city's blessing; the cost puts it on
/// the bottom of its owner's library, and its controller takes an extra
/// turn.
#[test]
fn timestream_navigator_extra_turn_with_the_citys_blessing() {
    let board = |lands: usize| {
        Scenario::new()
            .battlefield(P0, &[TIMESTREAM_NAVIGATOR])
            .battlefield(P0, &vec![ISLAND; lands])
            .unknown_library(P0, 3)
            .build()
    };
    // Nine permanents: no blessing (and nothing happened to give it).
    let s = board(8);
    let me = s.find_on_battlefield(P0, &TIMESTREAM_NAVIGATOR).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let idx = ability_index(&s, me, "extra turn");
    assert!(activate(&s, P0, me, idx, vec![], Payment::tap(&islands[..4])).is_err());
    // Ten: the blessing comes as soon as anything happens (ascend).
    let s = board(9);
    let me = s.find_on_battlefield(P0, &TIMESTREAM_NAVIGATOR).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let s = act(&s, GameAction::pass(P0));
    let s = act(&s, GameAction::pass(P1));
    assert!(s.player(P0).citys_blessing);
    let s = advance_until(&s, |s| {
        s.priority == Some(P0) && s.turn.step == Step::PostcombatMain
    });
    let s = activate(&s, P0, me, idx, vec![], Payment::tap(&islands[..4])).unwrap();
    assert!(s.find_on_battlefield(P0, &TIMESTREAM_NAVIGATOR).is_none());
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(bottom).unwrap().card.oracle_id,
        Some(TIMESTREAM_NAVIGATOR)
    );
    let s = resolve_top(&s);
    assert_eq!(s.turn.extra_turns.len(), 1);
}

/// Crafty Cutpurse: flashed in, the Treasure an opponent would create this
/// turn is created under its controller's control (still owned by them).
#[test]
fn crafty_cutpurse_takes_the_opponents_tokens() {
    let s = Scenario::new()
        .hand(P0, &[CRAFTY_CUTPURSE])
        .mana(P0, ManaType::Blue, 4)
        .card_in_hand(
            P1,
            CardDefinition::instant(OracleId::new("rix-u-loot"), "Test Loot", "{0}").spell(
                vec![],
                Effect::create_tokens(
                    mtg_engine::cards::token(&mtg_engine::cards::token_ids::TREASURE).unwrap(),
                    1,
                ),
            ),
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRAFTY_CUTPURSE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = act(&s, GameAction::pass(P0));
    let card = s.find_in_hand_named(P1, "Test Loot").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    let treasure = s
        .permanents()
        .find(|o| o.card.name == "Treasure Token")
        .expect("a Treasure");
    assert_eq!((treasure.controller, treasure.owner), (P0, P1));
}

/// Rulings: Crafty Cutpurse's effect applies before Anointed Procession's,
/// so an opponent's Procession doesn't double the tokens; tokens that would
/// be created attacking are only tapped, as their controller isn't the
/// attacking player. Rule 111.2: that opponent still creates them, so their
/// Xorn adds a Treasure. Rule 111.13: a copy of a creature spell isn't
/// created, so it stays with its controller.
#[test]
fn crafty_cutpurse_applies_before_what_multiplies_the_tokens() {
    let treasure = mtg_engine::cards::token(&mtg_engine::cards::token_ids::TREASURE).unwrap();
    let loot = CardDefinition::instant(OracleId::new("rix-u-loot"), "Test Loot", "{0}")
        .spell(vec![], Effect::create_tokens(treasure, 1));
    let s = Scenario::new()
        .battlefield(P0, &[ANOINTED_PROCESSION, XORN, HERO_OF_BLADEHOLD])
        .hand(P0, &[GRIZZLY_BEARS, DOUBLE_MAJOR])
        .card_in_hand(P0, loot)
        .hand(P1, &[CRAFTY_CUTPURSE])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 4)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = Target::Object(s.stack[0].source_object());
    let s = cast(&s, P0, &DOUBLE_MAJOR, vec![bears], Payment::from_pool());
    let s = act(&s, GameAction::pass(P0));
    let s = cast(&s, P1, &CRAFTY_CUTPURSE, vec![], Payment::from_pool());
    let s = settle(&s);
    let of = |s: &GameState, name: &str| {
        s.permanents()
            .filter(|o| o.card.is_token && o.card.name == name)
            .map(|o| (o.controller, o.owner))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(&s, "Grizzly Bears"), vec![(P0, P0)]);
    let card = s.find_in_hand_named(P0, "Test Loot").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(of(&s, "Treasure Token"), vec![(P1, P0); 2]);
    let hero = s.find_on_battlefield(P0, &HERO_OF_BLADEHOLD).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = settle(&attack(&s, P0, &[hero], P1));
    let soldiers: Vec<_> = s
        .permanents()
        .filter(|o| o.card.is_token && o.card.name.starts_with("Soldier"))
        .map(|o| (o.controller, o.tapped, o.attacking.is_some()))
        .collect();
    assert_eq!(soldiers, vec![(P1, true, false); 2]);
}

/// Ruling: if it leaves the battlefield before its enters trigger resolves,
/// the cards still go to exile and stay there.
#[test]
fn induced_amnesia_that_left_before_its_trigger_resolves_keeps_the_cards_exiled() {
    let s = Scenario::new()
        .hand(P0, &[INDUCED_AMNESIA, DISENCHANT])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P1, &[FOREST, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INDUCED_AMNESIA,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let amnesia = s.find_on_battlefield(P0, &INDUCED_AMNESIA).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(amnesia)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &INDUCED_AMNESIA).is_none());
    assert_eq!(s.player(P1).hand.len(), 2, "drew two");
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_none());
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    let _ = exiled(&s, &GRIZZLY_BEARS);
    let _ = exiled(&s, &HILL_GIANT);
}

/// Ruling: Seafloor Oracle still triggers when it is dealt lethal combat
/// damage at the same time another Merfolk deals combat damage to a player.
#[test]
fn seafloor_oracle_still_draws_when_it_dies_in_the_same_damage_step() {
    let s = Scenario::new()
        .battlefield(P0, &[SEAFLOOR_ORACLE, SWORN_GUARDIAN])
        .battlefield(P1, &[HILL_GIANT])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .build();
    let oracle = s.find_on_battlefield(P0, &SEAFLOOR_ORACLE).unwrap();
    let guardian = s.find_on_battlefield(P0, &SWORN_GUARDIAN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[oracle, guardian], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, giant, oracle);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert!(
        s.find_on_battlefield(P0, &SEAFLOOR_ORACLE).is_none(),
        "dealt lethal damage"
    );
    let s = settle(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}
