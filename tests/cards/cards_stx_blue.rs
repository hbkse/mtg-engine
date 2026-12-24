//! Strixhaven: School of Mages (STX): blue cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Pop Quiz --------------------------------------------------------------------------

fn pop_quiz() -> GameState {
    let s = Scenario::new()
        .mana(P0, ManaType::Blue, 3)
        .hand(P0, &[POP_QUIZ])
        .library(P0, &[ISLAND, FOREST])
        .sideboard(P0, &[REDIRECT_LIGHTNING])
        .build();
    resolve_top(&cast(&s, P0, &POP_QUIZ, vec![], Payment::from_pool()))
}

/// Pop Quiz: draw a card, then learn by discarding it to draw another.
#[test]
fn pop_quiz_draws_then_may_rummage() {
    let s = pop_quiz();
    let island = s.find_in_hand(P0, &ISLAND).expect("drew the Island");
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_none());
}

/// Pop Quiz: or, without discarding, fetch a Lesson from outside the game.
#[test]
fn pop_quiz_may_fetch_a_lesson() {
    let s = pop_quiz();
    let s = choose(&s, P0, vec![]);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_none());
}

fn blue_hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Arcane Subtraction: "Target creature gets -4/-0 until end of turn. Learn."
#[test]
fn arcane_subtraction_shrinks_power_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[ARCANE_SUBTRACTION])
        .battlefield(P1, &[SERRA_ANGEL])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCANE_SUBTRACTION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(angel), s.toughness(angel)), (Some(0), Some(4)));
    let s = option(&s, P0, 0);
    assert!(blue_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Archmage Emeritus: magecraft, draw a card.
#[test]
fn archmage_emeritus_draws_on_instants_and_sorceries() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHMAGE_EMERITUS])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "a creature spell: no trigger");
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Bury in Books: "This spell costs {2} less to cast if it targets an
/// attacking creature. Put target creature into its owner's library second
/// from the top."
#[test]
fn bury_in_books_costs_two_less_against_an_attacker_and_goes_second_from_the_top() {
    let s = Scenario::new()
        .hand(P0, &[BURY_IN_BOOKS])
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .step(Step::DeclareAttackers)
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&s, P0, &[angel], P1);
    assert!(
        try_cast(
            &s,
            P0,
            &BURY_IN_BOOKS,
            vec![Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err(),
        "not attacking: full price"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BURY_IN_BOOKS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_none());
    let second = s.player(P0).library[1];
    assert_eq!(
        s.object(second).unwrap().card.oracle_id.as_ref(),
        Some(&SERRA_ANGEL)
    );
}

/// Divide by Zero: "Return target spell or permanent with mana value 1 or
/// greater to its owner's hand. Learn."
#[test]
fn divide_by_zero_bounces_a_permanent_with_mana_value_one_or_more_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[DIVIDE_BY_ZERO])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DIVIDE_BY_ZERO,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 0"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVIDE_BY_ZERO,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(blue_hand_has(&s, P1, &SERRA_ANGEL));
    let s = option(&s, P0, 0);
    assert!(blue_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

#[test]
fn divide_by_zero_returns_a_spell_to_its_owners_hand() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[SERRA_ANGEL])
        .hand(P0, &[DIVIDE_BY_ZERO])
        .mana(P1, ManaType::White, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
    let angel = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIVIDE_BY_ZERO,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(blue_hand_has(&s, P1, &SERRA_ANGEL));
    assert!(s.stack.is_empty());
}

/// Dream Strix.
#[test]
fn dream_strix_is_sacrificed_when_a_spell_targets_it() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_STRIX])
        .hand(P0, &[LIGHTNING_BOLT])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let strix = s.find_on_battlefield(P0, &DREAM_STRIX).unwrap();
    assert!(s.has_keyword(strix, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(strix)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(
        s.find_in_graveyard(P0, &DREAM_STRIX).is_some(),
        "sacrificed"
    );
}

#[test]
fn dream_strix_learns_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_STRIX])
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P1, &[DREAM_STRIX])
        .sideboard(P1, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::Red, 1)
        .build();
    let strix = s.find_on_battlefield(P0, &DREAM_STRIX).unwrap();
    let _ = strix;
    // A dies trigger needs the Strix to die without being targeted by a
    // spell: a combat death.
    let s = Scenario::new()
        .battlefield(P0, &[DREAM_STRIX])
        .battlefield(P1, &[SERRA_ANGEL])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .step(Step::DeclareAttackers)
        .build();
    let strix = s.find_on_battlefield(P0, &DREAM_STRIX).unwrap();
    let s = attack(&s, P0, &[strix], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = block(&s, P1, angel, strix);
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(blue_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Frost Trickster.
#[test]
fn frost_trickster_taps_and_freezes_an_opposing_creature() {
    let s = Scenario::new()
        .hand(P0, &[FROST_TRICKSTER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FROST_TRICKSTER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(cub)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an opponent's creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.object(angel).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.object(angel).unwrap().tapped);
}

/// Ingenious Mastery.
#[test]
fn ingenious_mastery_pays_x_to_draw_x() {
    let s = Scenario::new()
        .hand(P0, &[INGENIOUS_MASTERY])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &INGENIOUS_MASTERY,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.find_on_battlefield_named(P1, "Treasure Token").is_none());
}

#[test]
fn ingenious_mastery_for_three_draws_three_and_gives_the_opponent_treasures_and_a_scry() {
    let s = Scenario::new()
        .hand(P0, &[INGENIOUS_MASTERY])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let card = s.find_in_hand(P0, &INGENIOUS_MASTERY).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], alt).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 2);
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::Scry { .. },
            ..
        }) => assert_eq!(*player, P1, "they scry"),
        other => panic!("expected the opponent's scry, got {other:?}"),
    }
}

/// Kelpie Guide.
#[test]
fn kelpie_guide_untaps_another_permanent_of_yours() {
    let s = Scenario::new()
        .battlefield(P0, &[KELPIE_GUIDE])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .build();
    let guide = s.find_on_battlefield(P0, &KELPIE_GUIDE).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let index = ability_index(&s, guide, "Untap another");
    assert!(
        activate(
            &s,
            P0,
            guide,
            index,
            vec![Target::Object(guide)],
            Payment::default()
        )
        .is_err(),
        "another"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            guide,
            index,
            vec![Target::Object(cub)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(cub).unwrap().tapped);
}

#[test]
fn kelpie_guide_taps_a_permanent_only_with_eight_lands() {
    for (lands, can) in [(7usize, false), (8, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[KELPIE_GUIDE])
            .battlefield(P0, &vec![ISLAND; lands])
            .battlefield(P1, &[SERRA_ANGEL])
            .build();
        let guide = s.find_on_battlefield(P0, &KELPIE_GUIDE).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let index = ability_index(&s, guide, "Tap target permanent");
        let r = activate(
            &s,
            P0,
            guide,
            index,
            vec![Target::Object(angel)],
            Payment::default(),
        );
        assert_eq!(r.is_ok(), can, "{lands} lands");
        if let Ok(s) = r {
            assert!(resolve_top(&s).object(angel).unwrap().tapped);
        }
    }
}

/// Mentor's Guidance.
#[test]
fn mentors_guidance_copies_itself_if_you_control_a_wizard() {
    for (bf, copies) in [(vec![SOOTHSAYER_ADEPT], true), (vec![BEAR_CUB], false)] {
        let s = Scenario::new()
            .hand(P0, &[MENTORS_GUIDANCE])
            .battlefield(P0, &bf)
            .unknown_library(P0, 8)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = cast(&s, P0, &MENTORS_GUIDANCE, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), if copies { 2 } else { 1 }, "the trigger");
        let mut s = resolve_top(&s);
        for _ in 0..6 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                }) => keep_all(&s),
                Some(_) => panic!("unexpected {:?}", s.pending),
                None if s.stack.is_empty() => break,
                None => resolve_top(&s),
            };
        }
        assert_eq!(s.player(P0).hand.len(), if copies { 2 } else { 1 });
    }
}

/// Mercurial Transformation.
#[test]
fn mercurial_transformation_makes_a_permanent_a_frog_or_an_octopus() {
    for (choice, name, p) in [(0, "Frog", 1), (1, "Octopus", 4)] {
        let s = Scenario::new()
            .hand(P0, &[MERCURIAL_TRANSFORMATION])
            .battlefield(P1, &[SERRA_ANGEL, ISLAND])
            .mana(P0, ManaType::Blue, 2)
            .build();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &MERCURIAL_TRANSFORMATION,
                vec![Target::Object(island)],
                Payment::from_pool()
            )
            .is_err(),
            "nonland"
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &MERCURIAL_TRANSFORMATION,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        let s = option(&s, P0, choice);
        let c = s.characteristics(angel).unwrap();
        assert!(c.has_subtype(name) && !c.has_subtype("Angel"));
        assert_eq!((s.power(angel), s.toughness(angel)), (Some(p), Some(p)));
        assert!(!s.has_keyword(angel, Keyword::Flying));
    }
}

/// Multiple Choice.
#[test]
fn multiple_choice_does_what_x_says() {
    let run = |x: u32| {
        let s = Scenario::new()
            .hand(P0, &[MULTIPLE_CHOICE])
            .battlefield(P0, &[BEAR_CUB])
            .library(P0, &[ISLAND; 6])
            .mana(P0, ManaType::Blue, x + 1)
            .build();
        let mut s = resolve_top(&cast_x(
            &s,
            P0,
            &MULTIPLE_CHOICE,
            vec![],
            x,
            Payment::from_pool(),
        ));
        for _ in 0..8 {
            s = match s.pending.clone() {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Scry { .. },
                    ..
                }) => keep_all(&s),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    ..
                }) => option(&s, P0, 1),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChoiceOf { .. },
                    ..
                }) => option(&s, P0, 0),
                Some(Decision::EffectChoice {
                    choice: EffectChoice::ChooseObjects { candidates, .. },
                    ..
                }) => choose(&s, P0, vec![candidates[0]]),
                Some(other) => panic!("unexpected {other:?}"),
                None => break,
            };
        }
        s
    };
    // X = 1: scry 1, then draw.
    let s = run(1);
    assert_eq!(s.player(P0).hand.len(), 1);
    // X = 2: return one of your creatures.
    let s = run(2);
    assert!(blue_hand_has(&s, P0, &BEAR_CUB));
    // X = 3: a 4/4 Elemental.
    let s = run(3);
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(s.power(elemental), Some(4));
    assert_eq!(s.player(P0).hand.len(), 0);
    // X = 5: all of it.
    let s = run(5);
    assert!(s.find_on_battlefield_named(P0, "Elemental Token").is_some());
    assert!(blue_hand_has(&s, P0, &BEAR_CUB));
    assert_eq!(s.player(P0).hand.len(), 2, "the drawn card and the Bear");
}

/// Reject.
#[test]
fn reject_counters_a_creature_spell_and_exiles_it_unless_they_pay_three() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .hand(P1, &[SERRA_ANGEL, LIGHTNING_BOLT])
            .hand(P0, &[REJECT])
            .mana(P1, ManaType::White, 5)
            .mana(P1, ManaType::Colorless, 3)
            .mana(P0, ManaType::Blue, 2)
            .build();
        let s = cast(&s, P1, &SERRA_ANGEL, vec![], Payment::from_pool());
        let angel = s.stack[0].source_object();
        let s = act(&s, GameAction::pass(P1));
        let s = resolve_top(&cast(
            &s,
            P0,
            &REJECT,
            vec![Target::Object(angel)],
            Payment::from_pool(),
        ));
        let s = crate::common::pay(
            &s,
            P1,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        if pays {
            let s = resolve_top(&s);
            assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
        } else {
            exiled(&s, &SERRA_ANGEL);
            assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_none());
        }
    }
}

/// Resculpt.
#[test]
fn resculpt_exiles_an_artifact_or_creature_and_gives_its_controller_an_elemental() {
    let s = Scenario::new()
        .hand(P0, &[RESCULPT])
        .battlefield(P1, &[SOL_RING, ISLAND])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let ring = s.find_on_battlefield(P1, &SOL_RING).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RESCULPT,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESCULPT,
        vec![Target::Object(ring)],
        Payment::from_pool(),
    ));
    exiled(&s, &SOL_RING);
    let elemental = s.find_on_battlefield_named(P1, "Elemental Token").unwrap();
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(4), Some(4))
    );
}

/// Serpentine Curve.
#[test]
fn serpentine_curve_counts_instants_and_sorceries_in_graveyard_and_exile() {
    let s = Scenario::new()
        .hand(P0, &[SERPENTINE_CURVE])
        .graveyard(P0, &[OPT, BEAR_CUB])
        .graveyard(P1, &[OPT])
        .exile(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SERPENTINE_CURVE,
        vec![],
        Payment::from_pool(),
    ));
    let fractal = s.find_on_battlefield_named(P0, "Fractal Token").unwrap();
    // 1 + Opt (graveyard) + Lightning Bolt (exile); not the Bear or their Opt.
    assert_eq!((s.power(fractal), s.toughness(fractal)), (Some(3), Some(3)));
}

/// Snow Day.
#[test]
fn snow_day_freezes_two_creatures_and_loots() {
    let s = Scenario::new()
        .hand(P0, &[SNOW_DAY])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .library(P0, &[ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SNOW_DAY,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped && s.object(cub).unwrap().tapped);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![island]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and the discard");
}

/// Solve the Equation.
#[test]
fn solve_the_equation_finds_an_instant_or_sorcery() {
    let s = Scenario::new()
        .hand(P0, &[SOLVE_THE_EQUATION])
        .library(P0, &[BEAR_CUB, LIGHTNING_BOLT, OPT])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SOLVE_THE_EQUATION,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 2);
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    let s = choose(&s, P0, vec![bolt]);
    assert!(blue_hand_has(&s, P0, &LIGHTNING_BOLT));
}

/// Soothsayer Adept: "{1}{U}, {T}: Draw a card, then discard a card."
#[test]
fn soothsayer_adept_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[SOOTHSAYER_ADEPT])
        .library(P0, &[ISLAND, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let adept = s.find_on_battlefield(P0, &SOOTHSAYER_ADEPT).unwrap();
    let index = ability_index(&s, adept, "Draw a card");
    let s = resolve_top(&activate(&s, P0, adept, index, vec![], Payment::from_pool()).unwrap());
    // The only card in hand is discarded without a choice.
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
}

/// Symmetry Sage: magecraft, base power 2.
#[test]
fn symmetry_sage_sets_base_power_two_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[SYMMETRY_SAGE, SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let sage = s.find_on_battlefield(P0, &SYMMETRY_SAGE).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert!(s.has_keyword(sage, Keyword::Flying));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = choose_targets(&s, P0, vec![Target::Object(sage)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(sage), Some(2));
    assert_eq!(s.power(angel), Some(4));
}

/// Teachings of the Archaics: "If an opponent has more cards in hand than
/// you, draw two cards. Draw three cards instead if an opponent has at least
/// four more cards in hand than you."
#[test]
fn teachings_of_the_archaics_draws_by_the_hand_size_gap() {
    for (theirs, drawn) in [(0usize, 0usize), (1, 2), (3, 2), (4, 3), (6, 3)] {
        let s = Scenario::new()
            .hand(P0, &[TEACHINGS_OF_THE_ARCHAICS])
            .unknown_hand(P1, theirs)
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &TEACHINGS_OF_THE_ARCHAICS,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(
            s.player(P0).hand.len(),
            drawn,
            "{theirs} cards in their hand"
        );
    }
}

/// Tempted by the Oriq: gain control of up to one target creature or
/// planeswalker an opponent controls with mana value 3 or less.
#[test]
fn tempted_by_the_oriq_steals_a_cheap_creature() {
    let s = Scenario::new()
        .hand(P0, &[TEMPTED_BY_THE_ORIQ])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &TEMPTED_BY_THE_ORIQ,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPTED_BY_THE_ORIQ,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(cub).unwrap().controller, P0);
    // Control stays after the turn passes.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(s.object(cub).unwrap().controller, P0);
}

#[test]
fn tempted_by_the_oriq_may_choose_no_target() {
    let s = Scenario::new()
        .hand(P0, &[TEMPTED_BY_THE_ORIQ])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMPTED_BY_THE_ORIQ,
        vec![Target::Unchosen],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
}

/// Test of Talents: counters an instant or sorcery spell, then exiles every
/// card with its name from its controller's graveyard, hand and library; that
/// player draws a card for each one from their hand.
#[test]
fn test_of_talents_counters_and_exiles_copies_from_every_zone() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .library(P1, &[ISLAND, LIGHTNING_BOLT, ISLAND, ISLAND])
        .graveyard(P1, &[LIGHTNING_BOLT, OPT])
        .hand(P0, &[TEST_OF_TALENTS])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let bolt = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEST_OF_TALENTS,
        vec![Target::Object(bolt)],
        Payment::from_pool(),
    ));
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(
        candidates.len(),
        4,
        "the countered one, graveyard, hand, library"
    );
    let s = choose(&s, P0, candidates);
    assert_eq!(s.player(P0).life, 20, "countered");
    let exiled_bolts = s
        .exile
        .iter()
        .filter(|id| s.object(**id).unwrap().card.oracle_id.as_ref() == Some(&LIGHTNING_BOLT))
        .count();
    assert_eq!(exiled_bolts, 4);
    assert!(s.find_in_graveyard(P1, &OPT).is_some(), "other names stay");
    assert_eq!(
        s.player(P1).hand.len(),
        1,
        "one drawn for the one exiled from hand"
    );
}

/// Vortex Runner.
#[test]
fn vortex_runner_grows_and_is_unblockable_with_eight_lands() {
    for (lands, strong) in [(7usize, false), (8, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[VORTEX_RUNNER])
            .battlefield(P0, &vec![ISLAND; lands])
            .battlefield(P1, &[SERRA_ANGEL])
            .step(Step::DeclareAttackers)
            .build();
        let runner = s.find_on_battlefield(P0, &VORTEX_RUNNER).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        assert_eq!(s.power(runner), Some(if strong { 3 } else { 2 }));
        let s = attack(&s, P0, &[runner], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let blocked = apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: angel,
                    attacker: runner,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        );
        assert_eq!(blocked.is_err(), strong, "{lands} lands");
    }
}

/// Waterfall Aerialist: flying and ward {2}.
#[test]
fn waterfall_aerialist_counters_a_spell_unless_its_caster_pays_two() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WATERFALL_AERIALIST])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let aerialist = s.find_on_battlefield(P0, &WATERFALL_AERIALIST).unwrap();
    assert!(s.has_keyword(aerialist, Keyword::Flying));
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(aerialist)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = crate::common::pay(&s, P1, None);
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert!(
        s.find_on_battlefield(P0, &WATERFALL_AERIALIST).is_some(),
        "the Bolt is countered"
    );
}

/// Wormhole Serpent: "{3}{U}: Target creature can't be blocked this turn."
#[test]
fn wormhole_serpent_makes_a_creature_unblockable() {
    let s = Scenario::new()
        .battlefield(P0, &[WORMHOLE_SERPENT, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let serpent = s.find_on_battlefield(P0, &WORMHOLE_SERPENT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let index = ability_index(&s, serpent, "can't be blocked");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            serpent,
            index,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocked = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: angel,
                attacker: cub,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(blocked.is_err());
}

// ----- Jadzi, Oracle of Arcavios // Journey to the Oracle --------------------------------

#[test]
fn jadzi_returns_to_hand_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let jadzi = s
        .find_on_battlefield(P0, &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE)
        .unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, jadzi, "Return Jadzi");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            jadzi,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(bears)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert!(
        s.find_in_hand(P0, &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE)
            .is_some()
    );
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

fn jadzi_magecraft(top: OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[top, ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // Magecraft: reveal the top card.
    resolve_top(&s)
}

/// A revealed nonland card may be cast for {1} instead of its mana cost.
#[test]
fn jadzi_casts_a_revealed_nonland_card_for_one() {
    let s = jadzi_magecraft(GRIZZLY_BEARS);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        })
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_from(
        &s,
        P0,
        bears,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Offered),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    assert!(s.player(P0).mana_pool.is_empty(), "the {{1}} was paid");
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).life, 17);
}

/// Declined, the card stays on top of the library.
#[test]
fn jadzi_may_decline_to_cast_the_revealed_card() {
    let s = jadzi_magecraft(GRIZZLY_BEARS);
    let s = option(&s, P0, 0);
    assert!(find_in_library(&s, P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(
        s.player(P0).library[0],
        find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap()
    );
}

/// A revealed land card goes onto the battlefield.
#[test]
fn jadzi_puts_a_revealed_land_onto_the_battlefield() {
    let s = jadzi_magecraft(FOREST);
    let s = if s.pending.is_some() {
        panic!("{:?}", s.pending)
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

#[test]
fn journey_to_the_oracle_puts_lands_from_hand_and_may_return_itself_with_eight() {
    let build = |lands_in_play: usize| {
        let mut sc = Scenario::new()
            .hand(
                P0,
                &[
                    JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE,
                    FOREST,
                    FOREST,
                    GRIZZLY_BEARS,
                ],
            )
            .mana(P0, ManaType::Green, 4);
        for _ in 0..lands_in_play {
            sc = sc.battlefield(P0, &[FOREST]);
        }
        sc.build()
    };
    // Eight lands afterwards: a discard returns the spell.
    let s = build(6);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = try_cast_back_face(
        &s,
        P0,
        &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE,
        vec![],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, forests);
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 8);
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let returned = choose(&s, P0, vec![bears]);
    assert!(
        returned
            .find_in_hand(P0, &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE)
            .is_some()
    );
    assert!(returned.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let kept = choose(&s, P0, vec![]);
    assert!(
        kept.find_in_graveyard(P0, &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE)
            .is_some()
    );

    // Fewer than eight lands: no discard is offered.
    let s = build(2);
    let forests: Vec<ObjectId> = s
        .player(P0)
        .hand
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Forest")
        .collect();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &JADZI_ORACLE_OF_ARCAVIOS_JOURNEY_TO_THE_ORACLE,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, forests);
    assert!(s.pending.is_none());
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 4);
}

// ----- Torrent Sculptor // Flamethrower Sonata --------------------------------------------

fn cast_sculptor(graveyard: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[TORRENT_SCULPTOR_FLAMETHROWER_SONATA])
        .graveyard(P0, graveyard)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &TORRENT_SCULPTOR_FLAMETHROWER_SONATA,
        vec![],
        Payment::from_pool(),
    )))
}

/// Torrent Sculptor: exiles an instant or sorcery card from your graveyard and gets
/// counters equal to half its mana value, rounded up.
#[test]
fn torrent_sculptor_gets_half_the_exiled_cards_mana_value_rounded_up() {
    for (card, counters) in [(DIVINATION, 2), (LIGHTNING_BOLT, 1)] {
        let s = cast_sculptor(&[card.clone(), SERRA_ANGEL]);
        let sculptor = s
            .find_on_battlefield(P0, &TORRENT_SCULPTOR_FLAMETHROWER_SONATA)
            .unwrap();
        ability_index(&s, sculptor, "Ward");
        assert_eq!(
            s.object(sculptor)
                .unwrap()
                .counter(&CounterKind::PlusOnePlusOne) as i32,
            counters
        );
        assert!(s.find_in_graveyard(P0, &card).is_none());
        assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
    }
}

/// Torrent Sculptor: with several candidates you choose; with none it stays 2/2.
#[test]
fn torrent_sculptor_chooses_the_card_and_needs_one() {
    let s = cast_sculptor(&[DIVINATION, LIGHTNING_BOLT]);
    let divination = s.find_in_graveyard(P0, &DIVINATION).unwrap();
    let s = choose(&s, P0, vec![divination]);
    let sculptor = s
        .find_on_battlefield(P0, &TORRENT_SCULPTOR_FLAMETHROWER_SONATA)
        .unwrap();
    assert_eq!(s.power(sculptor), Some(4));
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    let s = cast_sculptor(&[SERRA_ANGEL]);
    let sculptor = s
        .find_on_battlefield(P0, &TORRENT_SCULPTOR_FLAMETHROWER_SONATA)
        .unwrap();
    assert_eq!(s.power(sculptor), Some(2));
    assert!(s.find_in_graveyard(P0, &SERRA_ANGEL).is_some());
}

fn sonata(hand: &[OracleId]) -> GameState {
    let mut cards = vec![TORRENT_SCULPTOR_FLAMETHROWER_SONATA];
    cards.extend_from_slice(hand);
    Scenario::new()
        .hand(P0, &cards)
        .library(P0, &[ISLAND, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 2)
        .build()
}

/// Flamethrower Sonata: discarding an instant or sorcery deals damage equal to its mana value.
#[test]
fn flamethrower_sonata_deals_damage_for_a_discarded_instant_or_sorcery() {
    let s = sonata(&[DIVINATION]);
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &TORRENT_SCULPTOR_FLAMETHROWER_SONATA,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &DIVINATION).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
    // The reflexive trigger asks for its target: a creature or planeswalker
    // you don't control.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(mine)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some(), "3 damage");
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
}

/// Flamethrower Sonata: a nonspell card discarded (or nothing to discard) deals no damage.
#[test]
fn flamethrower_sonata_deals_no_damage_for_other_cards() {
    for hand in [vec![SERRA_ANGEL], vec![]] {
        let s = sonata(&hand);
        let s = resolve_top(
            &try_cast_back_face(
                &s,
                P0,
                &TORRENT_SCULPTOR_FLAMETHROWER_SONATA,
                vec![],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert!(s.pending.is_none());
        assert!(s.stack.is_empty());
        assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew a card");
        assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    }
}

// ----- Expressive Iteration, Galazeth Prismari, Magma Opus, Oggyar Battle-Seer -----

/// Expressive Iteration: one card to your hand, one to the bottom, one exiled and playable this turn.
#[test]
fn expressive_iteration_splits_the_top_three() {
    let s = Scenario::new()
        .hand(P0, &[EXPRESSIVE_ITERATION])
        .library(P0, &[GRIZZLY_BEARS, FOREST, SHOCK, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPRESSIVE_ITERATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    // Of the two left, the Forest is exiled and the Shock goes to the bottom.
    let s = choose(&s, P0, vec![forest]);
    let s = if s.pending.is_some() {
        keep_all_order(&s)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let exiled_forest = exiled(&s, &FOREST);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Shock");
    // The exiled card may be played this turn.
    let s = act(&s, GameAction::play_land(P0, exiled_forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

fn keep_all_order(s: &GameState) -> GameState {
    match &s.pending {
        Some(Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(s, *player, cards.clone()),
        other => panic!("{other:?}"),
    }
}

/// Expressive Iteration with fewer than three cards: the card left over goes to the bottom, nothing
/// is exiled.
#[test]
fn expressive_iteration_with_two_cards_exiles_nothing() {
    let s = Scenario::new()
        .hand(P0, &[EXPRESSIVE_ITERATION])
        .library(P0, &[FOREST, SHOCK])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPRESSIVE_ITERATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Galazeth Prismari: flying; makes a Treasure; artifacts you control tap for mana only for
/// instants and sorceries.
#[test]
fn galazeth_prismari_makes_a_treasure_and_lets_artifacts_cast_spells() {
    let s = Scenario::new()
        .hand(P0, &[GALAZETH_PRISMARI])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &GALAZETH_PRISMARI,
        vec![],
        Payment::from_pool(),
    )));
    let g = s.find_on_battlefield(P0, &GALAZETH_PRISMARI).unwrap();
    assert!(s.has_keyword(g, Keyword::Flying));
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(4)));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn galazeth_prismari_artifact_mana_is_restricted() {
    let s = Scenario::new()
        .battlefield(P0, &[GALAZETH_PRISMARI, SPARE_SUPPLIES])
        .hand(P0, &[SHOCK, GRIZZLY_BEARS])
        .build();
    let supplies = s.find_on_battlefield(P0, &SPARE_SUPPLIES).unwrap();
    let granted = (0..6)
        .find(|i| s.mana_choices(supplies, *i).len() == 5)
        .expect("the granted mana ability");
    let source = ManaSource::new(supplies, granted, Some(ManaType::Red));
    let mut pay = Payment::default();
    pay.mana_sources.push(source.clone());
    assert!(try_cast(&s, P0, &SHOCK, vec![Target::Player(P1)], pay).is_ok());
    let mut pay = Payment::default();
    pay.mana_sources.push(ManaSource {
        mana_choice: Some(ManaType::Green),
        ..source
    });
    assert!(
        try_cast(&s, P0, &GRIZZLY_BEARS, vec![], pay).is_err(),
        "not an instant or sorcery"
    );
}

/// Magma Opus: 4 damage divided, tap two permanents, a 4/4 Elemental, two cards.
#[test]
fn magma_opus_does_all_four_things() {
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[MAGMA_OPUS])
        .library(P0, &[FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forests = s.find_all_on_battlefield(P1, &FOREST);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MAGMA_OPUS,
        vec![
            Target::Object(forests[0]),
            Target::Object(forests[1]),
            Target::Object(bears),
            Target::Object(bears),
            Target::Player(P1),
            Target::Player(P1),
        ],
        Payment::from_pool(),
    ));
    assert!(s.object(forests[0]).unwrap().tapped && s.object(forests[1]).unwrap().tapped);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 18);
    let el = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!((s.power(el), s.toughness(el)), (Some(4), Some(4)));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Magma Opus: discarding it from hand for {U/R}{U/R} makes a Treasure.
#[test]
fn magma_opus_discards_for_a_treasure() {
    let s = Scenario::new()
        .hand(P0, &[MAGMA_OPUS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let opus = s.find_in_hand(P0, &MAGMA_OPUS).unwrap();
    let i = ability_index(&s, opus, "Create a Treasure");
    let s = resolve_top(&activate(&s, P0, opus, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P0, &MAGMA_OPUS).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

/// Oggyar Battle-Seer: haste; {T}: Scry 1.
#[test]
fn oggyar_battle_seer_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[OGGYAR_BATTLE_SEER])
        .library(P0, &[FOREST, SHOCK])
        .build();
    let o = s.find_on_battlefield(P0, &OGGYAR_BATTLE_SEER).unwrap();
    assert!(s.has_keyword(o, Keyword::Haste));
    let i = ability_index(&s, o, "Scry 1");
    let s = resolve_top(&activate(&s, P0, o, i, vec![], Payment::default()).unwrap());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Magma Opus: the two permanents to tap must be different.
#[test]
fn magma_opus_refuses_the_same_permanent_twice() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[MAGMA_OPUS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let forest = s.find_all_on_battlefield(P1, &FOREST)[0];
    let r = try_cast(
        &s,
        P0,
        &MAGMA_OPUS,
        vec![Target::Object(forest), Target::Object(forest)],
        Payment::from_pool(),
    );
    assert!(r.is_err());
}

/// Uvilda, Dean of Perfection: the exiled card loses a refine counter each
/// of your upkeeps and, with none left, may be cast for {4} less, whatever
/// its timing.
#[test]
fn uvilda_refines_a_spell() {
    let uvilda = &UVILDA_DEAN_OF_PERFECTION_NASSARI_DEAN_OF_EXPRESSION;
    let s = Scenario::new()
        .battlefield(P0, &[uvilda.clone(), MOUNTAIN])
        // {4}{R}.
        .hand(P0, &[LAVA_AXE, GRIZZLY_BEARS])
        .unknown_library(P0, 12)
        .unknown_library(P1, 12)
        .build();
    let permanent = s.find_on_battlefield(P0, uvilda).unwrap();
    let axe = s.find_in_hand(P0, &LAVA_AXE).unwrap();
    let i = ability_index(&s, permanent, "refine");
    let s = resolve_top(&activate(&s, P0, permanent, i, vec![], Payment::default()).unwrap());
    // "You may".
    assert!(choose(&s, P0, vec![]).exile.is_empty());
    let mut s = choose(&s, P0, vec![axe]);
    let refine = |s: &GameState| {
        s.object(exiled(s, &LAVA_AXE))
            .unwrap()
            .counter(&CounterKind::Named("refine".into()))
    };
    assert_eq!(refine(&s), 3);
    for left in [2, 1, 0] {
        s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        s = resolve_top(&s);
        assert_eq!(refine(&s), left);
        if left > 0 {
            s = advance_until(&s, |s| s.turn.active_player == P1);
        }
    }
    // The last counter's trigger.
    let s = resolve_top(&s);
    let axe = exiled(&s, &LAVA_AXE);
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let face = vec![Target::Player(P1)];
    assert!(cast_from(&s, P0, axe, face.clone(), Payment::default()).is_err());
    let s = cast_from(&s, P0, axe, face, Payment::tap(&[mountain])).unwrap();
    assert_eq!(resolve_top(&s).player(P1).life, 15);
}

/// Nassari, Dean of Expression: the opponent's top card may be cast this
/// turn with mana of any color, which doesn't pay for {C} (rules 609.4b,
/// 107.4c), and casting it from exile puts a counter on Nassari.
#[test]
fn nassari_casts_the_opponents_top_card() {
    let nassari = &UVILDA_DEAN_OF_PERFECTION_NASSARI_DEAN_OF_EXPRESSION;
    let at_main = |top: &OracleId, mana: ManaType| {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield_transformed(P0, std::slice::from_ref(nassari))
            .library(P1, &[top.clone(), FOREST, FOREST])
            .unknown_library(P0, 5)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::PrecombatMain && s.priority.is_some()
        });
        Scenario::new().mana(P0, mana, 4).add_to(&s)
    };
    let s = at_main(&GRIZZLY_BEARS, ManaType::Red);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap();
    let s = resolve_top(&resolve_top(&s));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let id = s.find_on_battlefield(P0, nassari).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(5), Some(5)));

    // {3}{C}.
    for (mana, pays) in [(ManaType::Colorless, true), (ManaType::Red, false)] {
        let s = at_main(&THOUGHT_KNOT_SEER, mana);
        let seer = exiled(&s, &THOUGHT_KNOT_SEER);
        assert_eq!(
            cast_from(&s, P0, seer, vec![], Payment::from_pool()).is_ok(),
            pays
        );
    }
}
