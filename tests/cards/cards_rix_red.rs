//! Rivals of Ixalan (RIX): red cards.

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

fn refused_targets(s: &GameState, targets: Vec<Target>) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets,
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

// ----- Brazen Freebooter --------------------------------------------------

#[test]
fn brazen_freebooter_makes_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[BRAZEN_FREEBOOTER])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BRAZEN_FREEBOOTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

// ----- Buccaneer's Bravado ------------------------------------------------

#[test]
fn buccaneers_bravado_gives_first_strike_or_double_strike_to_a_pirate() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TRAILBLAZER, GRIZZLY_BEARS])
        .hand(P0, &[BUCCANEERS_BRAVADO])
        .mana(P0, ManaType::Red, 2)
        .build();
    let pirate = s.find_on_battlefield(P0, &GOBLIN_TRAILBLAZER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let go = |target: ObjectId, mode: usize| try_cast_modal(&s, target, mode);
    fn try_cast_modal(
        s: &GameState,
        target: ObjectId,
        mode: usize,
    ) -> Result<GameState, InvalidAction> {
        let card = s.find_in_hand(P0, &BUCCANEERS_BRAVADO).unwrap();
        apply(
            s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
            &ApplyFlags::NONE,
        )
    }
    // Mode 1 needs a Pirate; mode 0 takes any creature.
    assert!(go(bears, 1).is_err());
    let m0 = resolve_top(&go(bears, 0).unwrap());
    assert_eq!((m0.power(bears), m0.toughness(bears)), (Some(3), Some(3)));
    assert!(m0.has_keyword(bears, Keyword::FirstStrike));
    assert!(!m0.has_keyword(bears, Keyword::DoubleStrike));
    let m1 = resolve_top(&go(pirate, 1).unwrap());
    assert_eq!((m1.power(pirate), m1.toughness(pirate)), (Some(3), Some(2)));
    assert!(m1.has_keyword(pirate, Keyword::DoubleStrike));
}

// ----- Charging Tuskodon --------------------------------------------------

#[test]
fn charging_tuskodon_deals_double_combat_damage_to_a_player() {
    for (blocker, life) in [(None, 12), (Some(HILL_GIANT), 18)] {
        let mut sc = Scenario::new().battlefield(P0, &[CHARGING_TUSKODON]);
        if let Some(b) = &blocker {
            sc = sc.battlefield(P1, std::slice::from_ref(b));
        }
        let s = sc.build();
        let tusk = s.find_on_battlefield(P0, &CHARGING_TUSKODON).unwrap();
        assert!(s.has_keyword(tusk, Keyword::Trample));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = act(&attack(&s, P0, &[tusk], P1), GameAction::pass(P0));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = if blocker.is_some() {
            let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
            block(&s, P1, giant, tusk)
        } else {
            act(&s, GameAction::declare_blockers(P1, vec![]).build())
        };
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        // Unblocked: 4 doubled. Blocked by a 3/3: 1 tramples over, doubled
        // to 2 as it's dealt.
        assert_eq!(s.player(P1).life, life, "{blocker:?}");
    }
}

// ----- Daring Buccaneer ---------------------------------------------------

#[test]
fn daring_buccaneer_reveals_a_pirate_or_pays_two_more() {
    let build = |hand: &[OracleId], red: u32| {
        Scenario::new()
            .hand(P0, &[DARING_BUCCANEER])
            .hand(P0, hand)
            .mana(P0, ManaType::Red, red)
            .build()
    };
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    let s = build(&[], 3);
    assert!(
        try_cast(
            &s,
            P0,
            &DARING_BUCCANEER,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_ok()
    );
    let s = build(&[], 2);
    assert!(
        try_cast(
            &s,
            P0,
            &DARING_BUCCANEER,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_err()
    );
    let s = build(&[GOBLIN_TRAILBLAZER, GRIZZLY_BEARS], 1);
    let pirate = s.find_in_hand(P0, &GOBLIN_TRAILBLAZER).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DARING_BUCCANEER,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(bears)
            ])
        )
        .is_err(),
        "not a Pirate"
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &DARING_BUCCANEER,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(pirate),
            ]),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &DARING_BUCCANEER).is_some());
}

// ----- Dire Fleet Daredevil -----------------------------------------------

#[test]
fn dire_fleet_daredevil_casts_an_opponents_instant_with_any_mana_and_exiles_it() {
    let s = Scenario::new()
        .graveyard(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .graveyard(P0, &[SHOCK])
        .hand(P0, &[DIRE_FLEET_DAREDEVIL])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let theirs = s.find_in_graveyard(P1, &LIGHTNING_BOLT).unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let mine = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_FLEET_DAREDEVIL,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [bears, mine] {
        assert!(refused_targets(&s, vec![Target::Object(bad)]));
    }
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(theirs)]));
    let card = exiled(&s, &LIGHTNING_BOLT);
    // White mana pays for the red spell.
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 17);
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_none());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none());
    assert!(
        s.exile.iter().any(|id| s
            .object(*id)
            .is_some_and(|o| o.card.oracle_id.as_ref() == Some(&LIGHTNING_BOLT))),
        "exiled instead of the graveyard"
    );
}

// ----- Forerunner of the Empire -------------------------------------------

#[test]
fn forerunner_of_the_empire_searches_for_a_dinosaur() {
    let s = Scenario::new()
        .hand(P0, &[FORERUNNER_OF_THE_EMPIRE])
        .library(P0, &[FOREST, ISLAND, ORAZCA_RAPTOR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORERUNNER_OF_THE_EMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    let raptor = find_in_library(&s, P0, &ORAZCA_RAPTOR).unwrap();
    let s = choose(&s, P0, vec![raptor]);
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(
        s.object(top).unwrap().card.oracle_id.as_ref(),
        Some(&ORAZCA_RAPTOR)
    );
}

#[test]
fn forerunner_of_the_empire_pings_everything_when_your_dinosaur_enters() {
    for (answer, damaged) in [(1, 1), (0, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[FORERUNNER_OF_THE_EMPIRE, GRIZZLY_BEARS])
            .battlefield(P1, &[SAVANNAH_LIONS])
            .hand(P0, &[ORAZCA_RAPTOR])
            .mana(P0, ManaType::Red, 4)
            .build();
        let me = s
            .find_on_battlefield(P0, &FORERUNNER_OF_THE_EMPIRE)
            .unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let s = resolve_top(&cast(&s, P0, &ORAZCA_RAPTOR, vec![], Payment::from_pool()));
        let s = option(&resolve_top(&s), P0, answer);
        assert_eq!(s.object(me).unwrap().damage, damaged);
        assert_eq!(s.object(bears).unwrap().damage, damaged);
        assert_eq!(s.object(lions).map_or(damaged, |o| o.damage), damaged);
    }
}

#[test]
fn forerunner_of_the_empire_ignores_non_dinosaurs_and_opposing_dinosaurs() {
    let s = Scenario::new()
        .battlefield(P0, &[FORERUNNER_OF_THE_EMPIRE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORERUNNER_OF_THE_EMPIRE])
        .hand(P1, &[ORAZCA_RAPTOR])
        .mana(P1, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P1, &ORAZCA_RAPTOR, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
}

// ----- Form of the Dinosaur -----------------------------------------------

#[test]
fn form_of_the_dinosaur_sets_your_life_total_to_fifteen() {
    for (before, after) in [(4, 15), (40, 15)] {
        let s = Scenario::new()
            .life(P0, before)
            .hand(P0, &[FORM_OF_THE_DINOSAUR])
            .mana(P0, ManaType::Red, 6)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &FORM_OF_THE_DINOSAUR,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, after);
    }
}

#[test]
fn form_of_the_dinosaur_fights_an_opposing_creature_each_upkeep() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[FORM_OF_THE_DINOSAUR, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "opponent's"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(
        s.player(P0).life,
        17,
        "it deals damage equal to its power to you"
    );
}

// ----- Frilled Deathspitter -----------------------------------------------

#[test]
fn frilled_deathspitter_deals_two_to_an_opponent_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[FRILLED_DEATHSPITTER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &FRILLED_DEATHSPITTER).unwrap();
    let s = resolve_top(&bolt(&s, Target::Object(me)));
    assert!(refused_targets(&s, vec![Target::Player(P0)]), "an opponent");
    let s = settle(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

// ----- Goblin Trailblazer / Orazca Raptor ---------------------------------

#[test]
fn goblin_trailblazer_has_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_TRAILBLAZER, ORAZCA_RAPTOR])
        .battlefield(P1, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .build();
    let me = s.find_on_battlefield(P0, &GOBLIN_TRAILBLAZER).unwrap();
    assert!(s.has_keyword(me, Keyword::Menace));
    let raptor = s.find_on_battlefield(P0, &ORAZCA_RAPTOR).unwrap();
    assert_eq!((s.power(raptor), s.toughness(raptor)), (Some(3), Some(4)));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = act(&attack(&s, P0, &[me], P1), GameAction::pass(P0));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let declare = |blockers: &[ObjectId]| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                blockers
                    .iter()
                    .map(|b| BlockDeclaration {
                        blocker: *b,
                        attacker: me,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(declare(&[bears]).is_err());
    assert!(declare(&[bears, lions]).is_ok());
}

// ----- Mutiny -------------------------------------------------------------

#[test]
fn mutiny_makes_one_opposing_creature_hit_another() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT, SAVANNAH_LIONS])
        .hand(P0, &[MUTINY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let try_with = |a: ObjectId, b: ObjectId| {
        try_cast(
            &s,
            P0,
            &MUTINY,
            vec![Target::Object(a), Target::Object(b)],
            Payment::from_pool(),
        )
    };
    assert!(
        try_with(mine, lions).is_err(),
        "first must be the opponent's"
    );
    assert!(try_with(giant, mine).is_err(), "second is that player's");
    assert!(try_with(giant, giant).is_err(), "another creature");
    let after = resolve_top(&try_with(giant, lions).unwrap());
    assert!(!alive(&after, lions), "3 damage kills the 2/1");
    assert!(alive(&after, giant));
}

// ----- Needletooth Raptor -------------------------------------------------

#[test]
fn needletooth_raptor_deals_five_to_an_opposing_creature_when_dealt_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[NEEDLETOOTH_RAPTOR, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &NEEDLETOOTH_RAPTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&bolt(&s, Target::Object(me)));
    assert!(
        refused_targets(&s, vec![Target::Object(bears)]),
        "opposing only"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(!alive(&s, angel));
}

// ----- Pirate's Pillage ---------------------------------------------------

#[test]
fn pirates_pillage_discards_draws_two_and_makes_two_treasures() {
    let s = Scenario::new()
        .hand(P0, &[PIRATES_PILLAGE, FOREST])
        .library(P0, &[ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Red, 4)
        .build();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    assert!(
        try_cast(&s, P0, &PIRATES_PILLAGE, vec![], Payment::from_pool()).is_err(),
        "the discard is a cost"
    );
    let s = settle(&cast(
        &s,
        P0,
        &PIRATES_PILLAGE,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(forest)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .count(),
        2
    );
}

// ----- Reckless Rage ------------------------------------------------------

#[test]
fn reckless_rage_hits_one_of_theirs_for_four_and_one_of_yours_for_two() {
    let s = Scenario::new()
        .battlefield(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RECKLESS_RAGE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let try_with =
        |targets: Vec<Target>| try_cast(&s, P0, &RECKLESS_RAGE, targets, Payment::from_pool());
    assert!(try_with(vec![Target::Object(giant), Target::Object(bears)]).is_err());
    assert!(try_with(vec![Target::Object(angel), Target::Object(angel)]).is_err());
    assert!(try_with(vec![Target::Object(angel)]).is_err());
    let after = resolve_top(&try_with(vec![Target::Object(angel), Target::Object(giant)]).unwrap());
    assert!(!alive(&after, angel));
    assert_eq!(after.object(giant).unwrap().damage, 2);
}

// ----- See Red ------------------------------------------------------------

#[test]
fn see_red_pumps_and_gives_first_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &SEE_RED, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
}

#[test]
fn see_red_is_sacrificed_unless_a_creature_attacked() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .step(Step::PostcombatMain)
            .attacked_this_turn(attacked)
            .battlefield(P0, &[GRIZZLY_BEARS])
            .attached(P0, &SEE_RED, P0, &GRIZZLY_BEARS)
            .build();
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = settle(&s);
        assert_eq!(
            s.find_on_battlefield(P0, &SEE_RED).is_some(),
            attacked,
            "attacked {attacked}"
        );
    }
}

// ----- Shake the Foundations ----------------------------------------------

#[test]
fn shake_the_foundations_pings_creatures_without_flying_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .hand(P0, &[SHAKE_THE_FOUNDATIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHAKE_THE_FOUNDATIONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!(s.object(angel).unwrap().damage, 0, "flying");
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Silverclad Ferocidons ----------------------------------------------

#[test]
fn silverclad_ferocidons_makes_each_opponent_sacrifice_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERCLAD_FEROCIDONS])
        .battlefield(P1, &[FOREST, ISLAND])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let me = s.find_on_battlefield(P0, &SILVERCLAD_FEROCIDONS).unwrap();
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = settle(&bolt(&s, Target::Object(me)));
    let s = choose(&s, P1, vec![forest]);
    assert!(s.find_on_battlefield(P1, &FOREST).is_none());
    assert!(s.find_on_battlefield(P1, &ISLAND).is_some());
    assert!(s.find_on_battlefield(P0, &SILVERCLAD_FEROCIDONS).is_some());
}

// ----- Stampeding Horncrest -----------------------------------------------

#[test]
fn stampeding_horncrest_has_haste_with_another_dinosaur() {
    let s = Scenario::new()
        .battlefield(P0, &[STAMPEDING_HORNCREST, ORAZCA_RAPTOR])
        .battlefield(P1, &[SUN_COLLARED_RAPTOR])
        .build();
    let me = s.find_on_battlefield(P0, &STAMPEDING_HORNCREST).unwrap();
    assert!(s.has_keyword(me, Keyword::Haste));
    let alone = Scenario::new()
        .battlefield(P0, &[STAMPEDING_HORNCREST])
        .battlefield(P1, &[SUN_COLLARED_RAPTOR])
        .build();
    let me = alone
        .find_on_battlefield(P0, &STAMPEDING_HORNCREST)
        .unwrap();
    assert!(
        !alone.has_keyword(me, Keyword::Haste),
        "an opponent's doesn't count"
    );
}

// ----- Storm Fleet Swashbuckler -------------------------------------------

#[test]
fn storm_fleet_swashbuckler_has_double_strike_with_the_citys_blessing() {
    for (others, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[STORM_FLEET_SWASHBUCKLER])
            .battlefield(P0, &vec![MOUNTAIN; others])
            .hand(P0, &[MOUNTAIN])
            .build();
        let me = s
            .find_on_battlefield(P0, &STORM_FLEET_SWASHBUCKLER)
            .unwrap();
        let s = play_land(&s, P0, &MOUNTAIN);
        assert_eq!(s.has_keyword(me, Keyword::DoubleStrike), blessing);
    }
}

// ----- Sun-Collared Raptor ------------------------------------------------

#[test]
fn sun_collared_raptor_pumps_for_three_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[SUN_COLLARED_RAPTOR])
        .mana(P0, ManaType::Red, 3)
        .build();
    let me = s.find_on_battlefield(P0, &SUN_COLLARED_RAPTOR).unwrap();
    assert!(s.has_keyword(me, Keyword::Trample));
    let i = ability_index(&s, me, "+3/+0");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(me), s.toughness(me)), (Some(4), Some(2)));
}

// ----- Swaggering Corsair -------------------------------------------------

#[test]
fn swaggering_corsair_enters_with_a_counter_after_attacking() {
    for (attacked, counters) in [(true, 1), (false, 0)] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[SWAGGERING_CORSAIR])
            .mana(P0, ManaType::Red, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SWAGGERING_CORSAIR,
            vec![],
            Payment::from_pool(),
        ));
        let me = s.find_on_battlefield(P0, &SWAGGERING_CORSAIR).unwrap();
        assert_eq!(counters_on(&s, me), counters);
        assert_eq!(s.power(me), Some(2 + counters as i32));
    }
}

// ----- Tilonalli's Crown --------------------------------------------------

#[test]
fn tilonallis_crown_pings_the_creature_and_gives_plus_three_and_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[TILONALLIS_CROWN])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &TILONALLIS_CROWN,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().damage, 1);
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(5), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

// ----- Tilonalli's Summoner -----------------------------------------------

#[test]
fn tilonallis_summoner_pays_x_for_attacking_elementals_exiled_at_end_of_turn() {
    for (extra, blessing) in [(0, false), (7, true)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[TILONALLIS_SUMMONER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P0, &vec![MOUNTAIN; extra])
            .build();
        let me = s.find_on_battlefield(P0, &TILONALLIS_SUMMONER).unwrap();
        let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
        let s = attack(&s, P0, &[me], P1);
        let s = resolve_top(&s);
        // Three Mountains: {X}{R} with X = 2.
        let s = pay(&s, P0, Some(Payment::tap(&mountains[..3])));
        let tokens: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.card.name == "Elemental Token")
            .map(|o| o.id)
            .collect();
        assert_eq!(tokens.len(), 2);
        assert_eq!(s.player(P0).citys_blessing, blessing, "{extra}");
        for t in &tokens {
            assert!(s.object(*t).unwrap().tapped);
        }
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        let s = settle(&s);
        let left = s
            .permanents()
            .filter(|o| o.card.name == "Elemental Token")
            .count();
        assert_eq!(left, if blessing { 2 } else { 0 }, "{extra}");
    }
}

#[test]
fn tilonallis_summoner_attack_trigger_is_optional() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TILONALLIS_SUMMONER, MOUNTAIN, MOUNTAIN])
        .build();
    let me = s.find_on_battlefield(P0, &TILONALLIS_SUMMONER).unwrap();
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Elemental Token")
            .count(),
        0
    );
}

/// Blood Sun: draws a card as it enters; a land played afterwards keeps
/// only its mana abilities, so it enters untapped and doesn't surveil.
#[test]
fn blood_sun_strips_lands_to_their_mana_abilities() {
    let s = Scenario::new()
        .hand(P0, &[BLOOD_SUN, RAUCOUS_THEATER])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLOOD_SUN, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2, "drew a card");
    let s = play_land(&s, P0, &RAUCOUS_THEATER);
    let theater = s.find_on_battlefield(P0, &RAUCOUS_THEATER).unwrap();
    assert!(!s.object(theater).unwrap().tapped);
    assert!(s.stack.is_empty() && s.pending.is_none(), "no surveil");
    assert!(
        s.characteristics(theater)
            .unwrap()
            .abilities
            .iter()
            .all(|a| a.is_mana_ability())
    );
}

// ----- Rekindling Phoenix -------------------------------------------------

#[test]
fn rekindling_phoenix_dies_and_the_elemental_brings_it_back_with_haste() {
    let s = Scenario::new()
        .step(Step::End)
        .battlefield(P0, &[REKINDLING_PHOENIX])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let phoenix = s.find_on_battlefield(P0, &REKINDLING_PHOENIX).unwrap();
    let s = settle(&bolt(&s, Target::Object(phoenix)));
    assert!(s.find_in_graveyard(P0, &REKINDLING_PHOENIX).is_some());
    let elemental = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Elemental Token")
        .map(|o| o.id)
        .expect("the 0/1 Elemental");
    assert_eq!(s.toughness(elemental), Some(1));
    // Its controller's next upkeep (the opponent's empty attack in between).
    let mut s = s;
    loop {
        s = advance_until(&s, |s| {
            s.pending.is_some()
                || (s.turn.active_player == P0
                    && s.turn.step == Step::Upkeep
                    && !s.stack.is_empty())
        });
        match &s.pending {
            Some(Decision::DeclareAttackers { player }) => {
                s = act(&s, GameAction::declare_attackers(*player, vec![]).build());
            }
            _ => break,
        }
    }
    if s.pending.is_some() {
        let card = s.find_in_graveyard(P0, &REKINDLING_PHOENIX).unwrap();
        s = choose_targets(&s, P0, vec![Target::Object(card)]);
    }
    let s = settle(&s);
    let phoenix = s.find_on_battlefield(P0, &REKINDLING_PHOENIX).unwrap();
    assert!(s.has_keyword(phoenix, Keyword::Haste));
    assert!(
        s.object(elemental)
            .is_none_or(|o| o.zone != Zone::Battlefield)
    );
    assert!(
        !s.permanents()
            .any(|o| o.controller == P0 && o.card.name == "Elemental Token")
    );
}

// ----- Tilonalli's Summoner (attacking tokens) ----------------------------

#[test]
fn tilonallis_summoner_tokens_are_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TILONALLIS_SUMMONER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .build();
    let me = s.find_on_battlefield(P0, &TILONALLIS_SUMMONER).unwrap();
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = attack(&s, P0, &[me], P1);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Elemental Token")
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    for t in tokens {
        assert!(s.object(t).unwrap().is_attacking());
    }
}

/// Ruling: if the target creature leaves, the ability does nothing at all,
/// so you take no damage.
#[test]
fn form_of_the_dinosaur_with_its_target_gone_deals_you_no_damage() {
    let s = Scenario::new()
        .step(Step::End)
        .active_player(P1)
        .battlefield(P0, &[FORM_OF_THE_DINOSAUR])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[LIGHTNING_BOLT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Upkeep && s.pending.is_some()
    });
    let mut s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let s = settle(&bolt(&s, Target::Object(giant)));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.player(P0).life, 20);
}

/// Ruling: if either target is illegal, no damage is dealt.
#[test]
fn mutiny_with_the_dealing_creature_gone_deals_no_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS])
        .hand(P0, &[MUTINY, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P0,
        &MUTINY,
        vec![Target::Object(giant), Target::Object(bears)],
        Payment::from_pool(),
    );
    let s = settle(&bolt(&s, Target::Object(giant)));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert_eq!(s.object(bears).unwrap().damage, 0);
}

/// Ruling: if one target is illegal, Reckless Rage still damages the other.
#[test]
fn reckless_rage_with_one_target_illegal_still_damages_the_other() {
    for kill_mine in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .hand(P0, &[RECKLESS_RAGE, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = cast(
            &s,
            P0,
            &RECKLESS_RAGE,
            vec![Target::Object(giant), Target::Object(bears)],
            Payment::from_pool(),
        );
        let first = if kill_mine { bears } else { giant };
        let s = settle(&bolt(&s, Target::Object(first)));
        // Either way both are dead: one to the Bolt, the other to the Rage.
        assert!(!alive(&s, bears), "kill_mine {kill_mine}");
        assert!(!alive(&s, giant), "kill_mine {kill_mine}");
    }
}
