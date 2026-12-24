//! Strixhaven: School of Mages (STX): white cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

// ----- Eager First-Year ------------------------------------------------------------------

/// Eager First-Year: magecraft — casting Lava Spike, casting Fork and
/// Fork's copy each give it +1/+0 (rule 707.10: copying triggers too).
#[test]
fn eager_first_year_grows_when_you_cast_or_copy() {
    let s = Scenario::new()
        .battlefield(P0, &[EAGER_FIRST_YEAR])
        .mana(P0, ManaType::Red, 3)
        .hand(P0, &[LAVA_SPIKE, FORK])
        .build();
    let first_year = s.find_on_battlefield(P0, &EAGER_FIRST_YEAR).unwrap();
    let s = cast(
        &s,
        P0,
        &LAVA_SPIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(first_year), Some(3), "cast");
    let spike = s.stack[0].source_object();
    let s = cast(
        &s,
        P0,
        &FORK,
        vec![Target::Object(spike)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(first_year), Some(4), "cast Fork");
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!(s.power(first_year), Some(5), "copied");
    assert_eq!(s.toughness(first_year), Some(2));
}

/// A creature spell doesn't trigger magecraft.
#[test]
fn eager_first_year_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[EAGER_FIRST_YEAR])
        .mana(P0, ManaType::Green, 1)
        .hand(P0, &[LLANOWAR_ELVES])
        .build();
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1, "no trigger");
}

fn white_hand_has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_hand(p, card).is_some()
}

/// Wandering Archaic: "Whenever an opponent casts an instant or sorcery
/// spell, they may pay {2}. If they don't, you may copy that spell. You may
/// choose new targets for the copy."
#[test]
fn wandering_archaic_copies_an_opponents_spell_unless_they_pay_two() {
    for pay in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS])
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, 2)
            .build();
        let s = cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        assert_eq!(s.stack.len(), 2, "the Bolt and the trigger");
        let s = resolve_top(&s);
        let s = crate::common::pay(
            &s,
            P1,
            if pay {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        if pay {
            assert_eq!(s.stack.len(), 1, "paid: no copy");
        } else {
            let s = option(&s, P0, 1);
            let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
            let s = resolve_top(&s);
            assert_eq!(s.player(P1).life, 17, "the copy hits its caster instead");
        }
    }
}

#[test]
fn wandering_archaic_is_a_four_four_and_ignores_creature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS])
        .hand(P1, &[BEAR_CUB])
        .mana(P1, ManaType::Green, 2)
        .build();
    let archaic = s
        .find_on_battlefield(P0, &WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS)
        .unwrap();
    assert_eq!((s.power(archaic), s.toughness(archaic)), (Some(4), Some(4)));
    let s = cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 1);
}

/// Explore the Vastlands (the back face, {3}): each player looks at the top
/// five, may reveal a land and/or an instant or sorcery card, puts those into
/// their hand and the rest on the bottom; each gains 3 life. The spell
/// resolves into the graveyard front face up (712.6a).
#[test]
fn explore_the_vastlands_lets_each_player_take_a_land_and_a_spell() {
    let s = Scenario::new()
        .hand(P0, &[WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS])
        .library(
            P0,
            &[BEAR_CUB, ISLAND, LIGHTNING_BOLT, FOREST, OPT, SERRA_ANGEL],
        )
        .library(
            P1,
            &[
                SERRA_ANGEL,
                MOUNTAIN,
                COUNTERSPELL,
                BEAR_CUB,
                BEAR_CUB,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let card = s
        .find_in_hand(P0, &WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS)
        .unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .back_face(true)
            .payment(Payment::from_pool())
            .build(),
    );
    let mut s = resolve_top(&s);
    for (player, land, spell) in [(P0, ISLAND, LIGHTNING_BOLT), (P1, MOUNTAIN, COUNTERSPELL)] {
        let pick = |name: &OracleId, s: &GameState| {
            s.player(player)
                .library
                .iter()
                .copied()
                .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(name))
                .unwrap()
        };
        let l = pick(&land, &s);
        let sp = pick(&spell, &s);
        s = choose(&s, player, vec![l, sp]);
        // Rules 101.4, 608.2e: both players' cards at the same time.
        assert_eq!(white_hand_has(&s, P0, &ISLAND), player == P1);
    }
    assert!(white_hand_has(&s, P0, &ISLAND) && white_hand_has(&s, P0, &LIGHTNING_BOLT));
    assert!(white_hand_has(&s, P1, &MOUNTAIN) && white_hand_has(&s, P1, &COUNTERSPELL));
    assert_eq!(s.player(P0).life, 23);
    assert_eq!(s.player(P1).life, 23);
    assert_eq!(s.player(P0).library.len(), 4);
    let gy = s
        .find_in_graveyard(P0, &WANDERING_ARCHAIC_EXPLORE_THE_VASTLANDS)
        .unwrap();
    assert_eq!(s.characteristics(gy).unwrap().name, "Wandering Archaic");
}

/// Environmental Sciences: "Search your library for a basic land card, reveal
/// it, put it into your hand, then shuffle. You gain 2 life."
#[test]
fn environmental_sciences_fetches_a_basic_land_and_gains_two() {
    let s = Scenario::new()
        .hand(P0, &[ENVIRONMENTAL_SCIENCES])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENVIRONMENTAL_SCIENCES,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(white_hand_has(&s, P0, &FOREST));
    assert_eq!(s.player(P0).life, 22);
}

/// Expanded Anatomy: two +1/+1 counters and vigilance.
#[test]
fn expanded_anatomy_adds_two_counters_and_vigilance() {
    let s = Scenario::new()
        .hand(P0, &[EXPANDED_ANATOMY])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPANDED_ANATOMY,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
}

/// Introduction to Annihilation: "Exile target nonland permanent. Its
/// controller draws a card."
#[test]
fn introduction_to_annihilation_exiles_and_its_controller_draws() {
    let s = Scenario::new()
        .hand(P0, &[INTRODUCTION_TO_ANNIHILATION])
        .battlefield(P1, &[SERRA_ANGEL, ISLAND])
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &INTRODUCTION_TO_ANNIHILATION,
            vec![Target::Object(island)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTRODUCTION_TO_ANNIHILATION,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    assert_eq!(s.player(P1).hand.len(), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Introduction to Prophecy: "Scry 2, then draw a card."
#[test]
fn introduction_to_prophecy_scries_then_draws() {
    let s = Scenario::new()
        .hand(P0, &[INTRODUCTION_TO_PROPHECY])
        .library(P0, &[ISLAND, BEAR_CUB, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTRODUCTION_TO_PROPHECY,
        vec![],
        Payment::from_pool(),
    ));
    let s = keep_all(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Mascot Exhibition: an Inkling, a Spirit and an Elemental.
#[test]
fn mascot_exhibition_makes_three_tokens() {
    let s = Scenario::new()
        .hand(P0, &[MASCOT_EXHIBITION])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASCOT_EXHIBITION,
        vec![],
        Payment::from_pool(),
    ));
    let inkling = s.find_on_battlefield_named(P0, "Inkling Token").unwrap();
    assert_eq!((s.power(inkling), s.toughness(inkling)), (Some(2), Some(1)));
    assert!(s.has_keyword(inkling, Keyword::Flying));
    let spirit = s.find_on_battlefield_named(P0, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));
    let elemental = s.find_on_battlefield_named(P0, "Elemental Token").unwrap();
    assert_eq!(
        (s.power(elemental), s.toughness(elemental)),
        (Some(4), Some(4))
    );
}

/// Ageless Guardian: a vanilla 1/4.
#[test]
fn ageless_guardian_is_a_vanilla_one_four() {
    let s = Scenario::new().battlefield(P0, &[AGELESS_GUARDIAN]).build();
    let guardian = s.find_on_battlefield(P0, &AGELESS_GUARDIAN).unwrap();
    assert_eq!(
        (s.power(guardian), s.toughness(guardian)),
        (Some(1), Some(4))
    );
}

/// Beaming Defiance: +2/+2 and hexproof on a creature you control.
#[test]
fn beaming_defiance_pumps_and_gives_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[BEAMING_DEFIANCE])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 2)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &BEAMING_DEFIANCE,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEAMING_DEFIANCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Hexproof));
}

/// Clever Lumimancer: magecraft, +2/+2.
#[test]
fn clever_lumimancer_grows_on_instants_and_sorceries_only() {
    let s = Scenario::new()
        .battlefield(P0, &[CLEVER_LUMIMANCER])
        .hand(P0, &[LIGHTNING_BOLT, BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let lumimancer = s.find_on_battlefield(P0, &CLEVER_LUMIMANCER).unwrap();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.power(lumimancer), Some(0));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(
        (s.power(lumimancer), s.toughness(lumimancer)),
        (Some(2), Some(3))
    );
}

/// Combat Professor: flying; at the beginning of combat, +1/+0 and vigilance.
#[test]
fn combat_professor_boosts_a_creature_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[COMBAT_PROFESSOR, BEAR_CUB])
        .build();
    let professor = s.find_on_battlefield(P0, &COMBAT_PROFESSOR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(professor, Keyword::Flying));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    assert_eq!(s.turn.step, Step::BeginningOfCombat);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
}

/// Defend the Campus.
#[test]
fn defend_the_campus_pumps_the_team_or_destroys_a_big_creature() {
    let s = Scenario::new()
        .hand(P0, &[DEFEND_THE_CAMPUS])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let team = resolve_top(&cast_mode(
        &s,
        P0,
        &DEFEND_THE_CAMPUS,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!((team.power(cub), team.toughness(cub)), (Some(3), Some(3)));
    assert_eq!(team.power(angel), Some(4), "only your creatures");
    let card = s.find_in_hand(P0, &DEFEND_THE_CAMPUS).unwrap();
    let small = apply(
        &s,
        GameAction::cast(P0, card)
            .mode(Some(1))
            .targets(vec![Target::Object(lions)])
            .payment(Payment::from_pool())
            .build(),
        &ApplyFlags::NONE,
    );
    assert!(small.is_err(), "power 4 or greater");
    let destroy = resolve_top(&cast_mode(
        &s,
        P0,
        &DEFEND_THE_CAMPUS,
        vec![Target::Object(angel)],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(destroy.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

/// Devastating Mastery.
#[test]
fn devastating_mastery_destroys_all_nonland_permanents() {
    let s = Scenario::new()
        .hand(P0, &[DEVASTATING_MASTERY])
        .battlefield(P0, &[BEAR_CUB, SOL_RING, ISLAND])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVASTATING_MASTERY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some(), "lands stay");
    assert!(s.pending.is_none());
}

#[test]
fn devastating_mastery_for_four_lets_an_opponent_bounce_two_first() {
    let s = Scenario::new()
        .hand(P0, &[DEVASTATING_MASTERY])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS, BEAR_CUB, FOREST])
        .mana(P0, ManaType::White, 4)
        .build();
    let card = s.find_in_hand(P0, &DEVASTATING_MASTERY).unwrap();
    let alt = Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], alt).unwrap());
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P1, vec![angel, lions]);
    assert!(white_hand_has(&s, P1, &SERRA_ANGEL));
    assert!(white_hand_has(&s, P1, &SAVANNAH_LIONS));
    assert!(
        s.find_on_battlefield(P1, &BEAR_CUB).is_none(),
        "the third is destroyed"
    );
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
}

/// Dueling Coach.
#[test]
fn dueling_coach_puts_a_counter_on_a_target_creature_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[DUELING_COACH])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &DUELING_COACH, vec![], Payment::from_pool()));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
}

#[test]
fn dueling_coach_spreads_counters_to_creatures_that_have_one() {
    let s = Scenario::new()
        .battlefield(P0, &[DUELING_COACH, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 5)
        .build();
    let coach = s.find_on_battlefield(P0, &DUELING_COACH).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let index = ability_index(&s, coach, "Put a +1/+1 counter on each");
    let s = resolve_top(&activate(&s, P0, coach, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        s.object(lions)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Elite Spellbinder.
#[test]
fn elite_spellbinder_exiles_a_nonland_card_its_owner_may_play_for_two_more() {
    let s = Scenario::new()
        .hand(P0, &[ELITE_SPELLBINDER])
        .hand(P1, &[LIGHTNING_BOLT, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ELITE_SPELLBINDER,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    let island = s.find_in_hand(P1, &ISLAND).unwrap();
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![island]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "nonland"
    );
    let s = choose(&s, P0, vec![bolt]);
    let bolt = exiled(&s, &LIGHTNING_BOLT);
    // It's P1's card: on their turn they may cast it from exile, for {2} more.
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::PrecombatMain
    });
    let mut one = s.clone();
    one.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    assert!(
        cast_from(
            &one,
            P1,
            bolt,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err(),
        "costs {{2}} more"
    );
    let mut three = s.clone();
    three.player_mut(P1).mana_pool.add(ManaType::Red, 3);
    let t = resolve_top(
        &cast_from(
            &three,
            P1,
            bolt,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P0).life, 17);
}

/// Expel: "Exile target tapped creature."
#[test]
fn expel_exiles_only_a_tapped_creature() {
    let s = Scenario::new()
        .hand(P0, &[EXPEL])
        .battlefield(P1, &[SERRA_ANGEL])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXPEL,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    exiled(&s, &BEAR_CUB);
}

/// Guiding Voice: "Put a +1/+1 counter on target creature. Learn."
#[test]
fn guiding_voice_adds_a_counter_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[GUIDING_VOICE])
        .battlefield(P0, &[BEAR_CUB])
        .sideboard(P0, &[ENVIRONMENTAL_SCIENCES, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GUIDING_VOICE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(cub), Some(3));
    let s = option(&s, P0, 0);
    assert!(
        white_hand_has(&s, P0, &ENVIRONMENTAL_SCIENCES),
        "a Lesson, not the Bear"
    );
}

/// Leonin Lightscribe: magecraft, creatures you control get +1/+1.
#[test]
fn leonin_lightscribe_pumps_your_creatures_on_magecraft() {
    let s = Scenario::new()
        .battlefield(P0, &[LEONIN_LIGHTSCRIBE, BEAR_CUB])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(angel), Some(4));
}

/// Pilgrim of the Ages.
#[test]
fn pilgrim_of_the_ages_may_fetch_a_plains() {
    let s = Scenario::new()
        .hand(P0, &[PILGRIM_OF_THE_AGES])
        .library(P0, &[FOREST, PLAINS])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILGRIM_OF_THE_AGES,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = if matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Optional { .. },
            ..
        })
    ) {
        option(&s, P0, 1)
    } else {
        s
    };
    let candidates = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a search, got {other:?}"),
    };
    assert_eq!(candidates.len(), 1, "only the Plains");
    let s = choose(&s, P0, candidates);
    assert!(white_hand_has(&s, P0, &PLAINS));
}

#[test]
fn pilgrim_of_the_ages_returns_from_the_graveyard_for_six() {
    let s = Scenario::new()
        .graveyard(P0, &[PILGRIM_OF_THE_AGES])
        .mana(P0, ManaType::Colorless, 6)
        .build();
    let pilgrim = s.find_in_graveyard(P0, &PILGRIM_OF_THE_AGES).unwrap();
    let index = ability_index(&s, pilgrim, "Return this card");
    let s = resolve_top(&activate(&s, P0, pilgrim, index, vec![], Payment::from_pool()).unwrap());
    assert!(white_hand_has(&s, P0, &PILGRIM_OF_THE_AGES));
}

/// Pillardrop Rescuer.
#[test]
fn pillardrop_rescuer_returns_a_cheap_creature_card() {
    let s = Scenario::new()
        .hand(P0, &[PILLARDROP_RESCUER])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL, OPT])
        .mana(P0, ManaType::White, 5)
        .build();
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLARDROP_RESCUER,
        vec![],
        Payment::from_pool(),
    ));
    for bad in [angel, opt] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bad)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a creature card with mana value 3 or less"
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert!(white_hand_has(&s, P0, &BEAR_CUB));
}

/// Professor of Symbology: learn.
#[test]
fn professor_of_symbology_learns() {
    let s = Scenario::new()
        .hand(P0, &[PROFESSOR_OF_SYMBOLOGY])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROFESSOR_OF_SYMBOLOGY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(white_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Reduce to Memory.
#[test]
fn reduce_to_memory_exiles_and_gives_its_controller_a_spirit() {
    let s = Scenario::new()
        .hand(P0, &[REDUCE_TO_MEMORY])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDUCE_TO_MEMORY,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    exiled(&s, &SERRA_ANGEL);
    let spirit = s.find_on_battlefield_named(P1, "Spirit Token").unwrap();
    assert_eq!((s.power(spirit), s.toughness(spirit)), (Some(3), Some(2)));
    assert!(s.find_on_battlefield_named(P0, "Spirit Token").is_none());
}

/// Secret Rendezvous.
#[test]
fn secret_rendezvous_draws_three_for_you_and_the_opponent() {
    let s = Scenario::new()
        .hand(P0, &[SECRET_RENDEZVOUS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SECRET_RENDEZVOUS,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P1).hand.len(), 3);
}

/// Semester's End.
#[test]
fn semesters_end_returns_creatures_with_a_counter_and_walkers_with_loyalty() {
    let s = Scenario::new()
        .hand(P0, &[SEMESTERS_END])
        .battlefield(P0, &[BEAR_CUB, ROWAN_FEARLESS_SPARKMAGE])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SEMESTERS_END,
            vec![Target::Object(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "you control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEMESTERS_END,
        vec![Target::Object(cub), Target::Object(rowan)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none(), "exiled");
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(3), Some(3)));
    let rowan = s
        .find_on_battlefield(P0, &ROWAN_FEARLESS_SPARKMAGE)
        .unwrap();
    assert_eq!(s.object(rowan).unwrap().counter(&CounterKind::Loyalty), 6);
}

/// Show of Confidence.
#[test]
fn show_of_confidence_copies_itself_for_each_other_spell_this_turn() {
    let s = Scenario::new()
        .hand(
            P0,
            &[SHOW_OF_CONFIDENCE, SHOW_OF_CONFIDENCE, LIGHTNING_BOLT],
        )
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // The first instant: no copy.
    let first = cast(
        &s,
        P0,
        &SHOW_OF_CONFIDENCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    assert_eq!(first.stack.len(), 2);
    let first = resolve_top(&resolve_top(&first));
    assert_eq!(first.power(cub), Some(3));
    // After a Bolt this turn: one copy.
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = cast(
        &s,
        P0,
        &SHOW_OF_CONFIDENCE,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    for _ in 0..6 {
        s = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { current, .. },
                ..
            }) => choose_targets(&s, P0, current.clone()),
            Some(_) => panic!("unexpected {:?}", s.pending),
            None if s.stack.is_empty() => break,
            None => resolve_top(&s),
        };
    }
    assert_eq!(s.power(cub), Some(4), "the spell and its copy");
}

/// Sparring Regimen: "When this enchantment enters, learn. Whenever you
/// attack, put a +1/+1 counter on target attacking creature and untap it."
#[test]
fn sparring_regimen_learns_and_boosts_an_attacker() {
    let s = Scenario::new()
        .hand(P0, &[SPARRING_REGIMEN])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPARRING_REGIMEN,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(white_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

#[test]
fn sparring_regimen_puts_a_counter_on_an_attacker_and_untaps_it() {
    let s = Scenario::new()
        .battlefield(P0, &[SPARRING_REGIMEN, BEAR_CUB, SAVANNAH_LIONS])
        .step(Step::DeclareAttackers)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = attack(&s, P0, &[cub], P1);
    assert!(s.object(cub).unwrap().tapped);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lions)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "an attacking creature"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(cub)]));
    assert_eq!(s.power(cub), Some(3));
    assert!(!s.object(cub).unwrap().tapped);
}

/// Stonebinder's Familiar: "Whenever one or more cards are put into exile
/// during your turn, put a +1/+1 counter on this creature. This ability
/// triggers only once each turn."
#[test]
fn stonebinders_familiar_grows_once_per_turn_when_cards_are_exiled_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEBINDERS_FAMILIAR])
        .battlefield_tapped(P1, &[SERRA_ANGEL, BEAR_CUB])
        .hand(P0, &[EXPEL, EXPEL])
        .mana(P0, ManaType::White, 6)
        .build();
    let familiar = s.find_on_battlefield(P0, &STONEBINDERS_FAMILIAR).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEL,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.power(familiar), Some(2));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    let s = if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    };
    assert_eq!(s.power(familiar), Some(2), "once each turn");
}

#[test]
fn stonebinders_familiar_ignores_exile_on_the_opponents_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[STONEBINDERS_FAMILIAR])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P1, &[EXPEL])
        .mana(P1, ManaType::White, 3)
        .build();
    let familiar = s.find_on_battlefield(P0, &STONEBINDERS_FAMILIAR).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P1,
        &EXPEL,
        vec![Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(familiar), Some(1));
}

/// Stonerise Spirit: "{4}, Exile a card from your graveyard: Target creature
/// gains flying until end of turn."
#[test]
fn stonerise_spirit_gives_flying_for_four_and_a_graveyard_card() {
    let s = Scenario::new()
        .battlefield(P0, &[STONERISE_SPIRIT, BEAR_CUB])
        .graveyard(P0, &[OPT])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let spirit = s.find_on_battlefield(P0, &STONERISE_SPIRIT).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(spirit, Keyword::Flying));
    let opt = s.find_in_graveyard(P0, &OPT).unwrap();
    let index = ability_index(&s, spirit, "gains flying");
    let payment = Payment {
        additional: vec![AdditionalCost::Exile(opt)],
        ..Payment::from_pool()
    };
    let s =
        resolve_top(&activate(&s, P0, spirit, index, vec![Target::Object(cub)], payment).unwrap());
    assert!(s.has_keyword(cub, Keyword::Flying));
    exiled(&s, &OPT);
}

/// Strict Proctor: "Whenever a permanent entering causes a triggered ability
/// to trigger, counter that ability unless its controller pays {2}."
#[test]
fn strict_proctor_counters_enter_triggers_unless_their_controller_pays_two() {
    for pays in [false, true] {
        let s = Scenario::new()
            .battlefield(P1, &[STRICT_PROCTOR])
            .hand(P0, &[TOME_RAIDER])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Blue, 3)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let s = resolve_top(&cast(&s, P0, &TOME_RAIDER, vec![], Payment::from_pool()));
        let s = resolve_top(&s);
        let s = crate::common::pay(
            &s,
            P0,
            if pays {
                Some(Payment::from_pool())
            } else {
                None
            },
        );
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.player(P0).hand.len(),
            usize::from(pays),
            "draw only if paid"
        );
    }
}

/// Study Break: "Tap up to two target creatures. Learn."
#[test]
fn study_break_taps_up_to_two_creatures_and_learns() {
    let s = Scenario::new()
        .hand(P0, &[STUDY_BREAK])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .sideboard(P0, &[EXPANDED_ANATOMY])
        .mana(P0, ManaType::White, 2)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STUDY_BREAK,
        vec![Target::Object(angel), Target::Object(cub)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped && s.object(cub).unwrap().tapped);
    let s = option(&s, P0, 0);
    assert!(white_hand_has(&s, P0, &EXPANDED_ANATOMY));
}

/// Thunderous Orator.
#[test]
fn thunderous_orator_gains_the_keywords_you_control_when_it_attacks() {
    let s = Scenario::new()
        .battlefield(P0, &[THUNDEROUS_ORATOR, SERRA_ANGEL, BEAR_CUB])
        .step(Step::DeclareAttackers)
        .build();
    let orator = s.find_on_battlefield(P0, &THUNDEROUS_ORATOR).unwrap();
    assert!(s.has_keyword(orator, Keyword::Vigilance));
    assert!(!s.has_keyword(orator, Keyword::Flying));
    let s = attack(&s, P0, &[orator], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(orator, Keyword::Flying), "Serra Angel flies");
    assert!(s.has_keyword(orator, Keyword::Vigilance));
    assert!(!s.has_keyword(orator, Keyword::Lifelink));
    assert!(!s.has_keyword(orator, Keyword::Trample));
}

// ----- Mila, Crafty Companion // Lukka, Wayward Bonder -----------------------------------

fn counters(s: &GameState, id: ObjectId, kind: &CounterKind) -> u32 {
    s.object(id).unwrap().counter(kind)
}

fn drain_w(mut s: GameState, p: PlayerId, target: Option<Target>) -> GameState {
    loop {
        if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            s = choose_targets(&s, p, target.into_iter().collect());
        } else if s.pending.is_none() && !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            return s;
        }
    }
}

/// Mila: when an opponent attacks planeswalkers you control, each of your
/// planeswalkers gets a loyalty counter; attacking you doesn't.
#[test]
fn mila_adds_loyalty_when_an_opponent_attacks_your_planeswalkers() {
    for at_walker in [true, false] {
        let s = Scenario::new()
            .active_player(P1)
            .step(Step::DeclareAttackers)
            .battlefield(
                P0,
                &[
                    MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER,
                    AJANI_SLEEPER_AGENT,
                    NAHIRI_THE_UNFORGIVING,
                ],
            )
            .battlefield(P1, &[HILL_GIANT])
            .build();
        let ajani = s.find_on_battlefield(P0, &AJANI_SLEEPER_AGENT).unwrap();
        let nahiri = s.find_on_battlefield(P0, &NAHIRI_THE_UNFORGIVING).unwrap();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let (a0, n0) = (
            counters(&s, ajani, &CounterKind::Loyalty),
            counters(&s, nahiri, &CounterKind::Loyalty),
        );
        let target = if at_walker {
            AttackTarget::Planeswalker(ajani)
        } else {
            AttackTarget::Player(P0)
        };
        let s = act(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: giant,
                    target,
                }],
            )
            .build(),
        );
        let s = drain_w(s, P0, None);
        let bump = u32::from(at_walker);
        assert_eq!(counters(&s, ajani, &CounterKind::Loyalty), a0 + bump);
        assert_eq!(counters(&s, nahiri, &CounterKind::Loyalty), n0 + bump);
    }
}

/// Mila: you may draw when an opponent's spell targets a permanent you
/// control; your own spells and the opponent's untargeted ones don't.
#[test]
fn mila_draws_when_an_opponent_targets_your_permanent() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    );
    // The trigger is P0's: accept the draw.
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);

    // The opponent targeting their own permanent is no trigger.
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P1, ManaType::Red, 1)
        .build();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(theirs)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger");
}

fn lukka(loyalty_bonus: u32) -> GameState {
    Scenario::new()
        .battlefield_transformed(P0, &[MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER])
        .counters(
            P0,
            &MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER,
            CounterKind::Loyalty,
            loyalty_bonus,
        )
        .hand(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P0, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build()
}

#[test]
fn lukka_discards_to_draw_and_draws_two_for_a_creature() {
    let s = lukka(0);
    let lukka = s
        .find_on_battlefield(P0, &MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER)
        .unwrap();
    assert_eq!(face_name(&s, lukka), "Lukka, Wayward Bonder");
    assert_eq!(counters(&s, lukka, &CounterKind::Loyalty), 5);
    let i = ability_index(&s, lukka, "You may discard a card");
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    // A creature card discarded: draw two cards.
    let go = |card: Option<ObjectId>| {
        let s = resolve_top(&activate(&s, P0, lukka, i, vec![], Payment::from_pool()).unwrap());
        match card {
            Some(c) => choose(&s, P0, vec![c]),
            None => choose(&s, P0, vec![]),
        }
    };
    let creature = go(Some(bears));
    assert_eq!(creature.player(P0).hand.len(), 1 + 2);
    let land = go(Some(forest));
    assert_eq!(land.player(P0).hand.len(), 1 + 1);
    let none = go(None);
    assert_eq!(none.player(P0).hand.len(), 2);
    assert_eq!(counters(&none, lukka, &CounterKind::Loyalty), 6);
}

#[test]
fn lukka_reanimates_with_haste_and_exiles_it_at_your_next_upkeep() {
    let s = lukka(0);
    let lukka = s
        .find_on_battlefield(P0, &MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER)
        .unwrap();
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, lukka, "Return target creature card");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            lukka,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let back = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(back, Keyword::Haste));
    assert_eq!(counters(&s, lukka, &CounterKind::Loyalty), 3);
    // Through the opponent's turn it stays; at my upkeep it is exiled.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    let s = drain_w(s, P0, None);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_none());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Hill Giant")
    );
}

#[test]
fn lukka_s_emblem_deals_damage_equal_to_the_power_of_each_creature_that_enters() {
    let s = lukka(2);
    let lukka = s
        .find_on_battlefield(P0, &MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER)
        .unwrap();
    let i = ability_index(&s, lukka, "emblem");
    let s = resolve_top(&activate(&s, P0, lukka, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &MILA_CRAFTY_COMPANION_LUKKA_WAYWARD_BONDER)
            .is_none()
    );
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 2);
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let s = drain_w(s, P0, Some(Target::Player(P1)));
    assert_eq!(s.player(P1).life, 18);
}

// ----- Selfless Glyphweaver // Deadly Vanity ---------------------------------------------

#[test]
fn selfless_glyphweaver_exiles_itself_to_protect_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[SELFLESS_GLYPHWEAVER_DEADLY_VANITY, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let weaver = s
        .find_on_battlefield(P0, &SELFLESS_GLYPHWEAVER_DEADLY_VANITY)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, weaver, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, weaver, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &SELFLESS_GLYPHWEAVER_DEADLY_VANITY)
            .is_none()
    );
    assert!(s.has_keyword(bears, Keyword::Indestructible));
    assert!(!s.has_keyword(giant, Keyword::Indestructible));
}

#[test]
fn deadly_vanity_destroys_everything_but_the_chosen_creature_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[SELFLESS_GLYPHWEAVER_DEADLY_VANITY])
        .battlefield(P0, &[GRIZZLY_BEARS, AJANI_SLEEPER_AGENT])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Black, 8)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(
        &try_cast_back_face(
            &s,
            P0,
            &SELFLESS_GLYPHWEAVER_DEADLY_VANITY,
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = choose(&s, P0, vec![angel]);
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P0, &AJANI_SLEEPER_AGENT).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_on_battlefield(P1, &FOREST).is_some(), "lands stay");
}

// ----- Shaile, Dean of Radiance // Embrose, Dean of Shadow -------------------------------

#[test]
fn shaile_puts_counters_on_creatures_that_entered_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(
            P0,
            &[SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW, BEAR_CUB],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let shaile = s
        .find_on_battlefield(P0, &SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW)
        .unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(shaile, Keyword::Flying));
    assert!(s.has_keyword(shaile, Keyword::Vigilance));
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, shaile, "Put a +1/+1 counter");
    let s = resolve_top(&activate(&s, P0, shaile, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, bears, &CounterKind::PlusOnePlusOne), 1);
    assert_eq!(counters(&s, cub, &CounterKind::PlusOnePlusOne), 0);
    assert_eq!(counters(&s, shaile, &CounterKind::PlusOnePlusOne), 0);
}

#[test]
fn embrose_shocks_a_creature_and_draws_when_a_creature_with_a_counter_dies() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW])
        .permanent(
            P0,
            cards::token(&cards::token_ids::INSECT_1_1_GREEN).unwrap(),
        )
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let embrose = s
        .find_on_battlefield(P0, &SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW)
        .unwrap();
    assert_eq!(face_name(&s, embrose), "Embrose, Dean of Shadow");
    let insect = s.find_on_battlefield_named(P0, "Insect Token").unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, embrose, "Put a +1/+1 counter");
    // Not itself.
    assert!(
        activate(
            &s,
            P0,
            embrose,
            i,
            vec![Target::Object(embrose)],
            Payment::from_pool()
        )
        .is_err()
    );
    // The opposing Giant (3/3 → 4/4) survives 2 damage.
    let hit = resolve_top(
        &activate(
            &s,
            P0,
            embrose,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(counters(&hit, giant, &CounterKind::PlusOnePlusOne), 1);
    assert_eq!(hit.object(giant).unwrap().damage, 2);
    assert_eq!(hit.player(P0).hand.len(), 0);
    // Your own Insect (1/1 → 2/2) dies to it, drawing a card.
    let s = resolve_top(
        &activate(
            &s,
            P0,
            embrose,
            i,
            vec![Target::Object(insect)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = drain_w(s, P0, None);
    assert!(s.find_on_battlefield_named(P0, "Insect Token").is_none());
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Elocution, Fracture, Humiliate, Inkling Summoning, Owlin Shieldmage -----

/// Exhilarating Elocution: two counters on the target; the other creatures you control get +1/+1.
#[test]
fn exhilarating_elocution_counters_the_target_and_pumps_the_others() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[EXHILARATING_ELOCUTION])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mine = s.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &EXHILARATING_ELOCUTION,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXHILARATING_ELOCUTION,
        vec![Target::Object(mine[0])],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(mine[0]), Some(4));
    assert_eq!(s.power(mine[1]), Some(3));
    assert_eq!(s.power(theirs), Some(2));
}

/// Fracture: destroys an artifact, an enchantment or a planeswalker, not a creature.
#[test]
fn fracture_destroys_artifacts_enchantments_and_planeswalkers() {
    for card in [
        SPARE_SUPPLIES,
        JOURNEY_TO_OBLIVION,
        NISSA_OF_SHADOWED_BOUGHS,
    ] {
        let s = Scenario::new()
            .battlefield(P1, &[card.clone(), GRIZZLY_BEARS])
            .hand(P0, &[FRACTURE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .build();
        let target = s.find_on_battlefield(P1, &card).unwrap();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        assert!(
            try_cast(
                &s,
                P0,
                &FRACTURE,
                vec![Target::Object(bears)],
                Payment::from_pool()
            )
            .is_err()
        );
        let s = resolve_top(&cast(
            &s,
            P0,
            &FRACTURE,
            vec![Target::Object(target)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &card).is_none());
    }
}

/// Humiliate: take a nonland card from the revealed hand, then a +1/+1 counter on your creature.
#[test]
fn humiliate_discards_a_nonland_card_and_adds_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[FOREST, SHOCK, GRIZZLY_BEARS])
        .hand(P0, &[HUMILIATE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HUMILIATE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![shock]);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![mine])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &SHOCK).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
    assert_eq!(s.power(mine), Some(3));
}

/// Inkling Summoning: a Lesson that makes a 2/1 flying Inkling.
#[test]
fn inkling_summoning_makes_a_flying_inkling() {
    let s = Scenario::new()
        .hand(P0, &[INKLING_SUMMONING])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_in_hand(P0, &INKLING_SUMMONING).unwrap();
    assert!(s.characteristics(id).unwrap().has_subtype("Lesson"));
    let s = resolve_top(&cast(
        &s,
        P0,
        &INKLING_SUMMONING,
        vec![],
        Payment::from_pool(),
    ));
    let ink = s.find_on_battlefield_named(P0, "Inkling Token").unwrap();
    assert_eq!((s.power(ink), s.toughness(ink)), (Some(2), Some(1)));
    assert!(s.has_keyword(ink, Keyword::Flying));
}

/// Owlin Shieldmage: flying; "Ward—Pay 3 life."
#[test]
fn owlin_shieldmage_has_ward_pay_three_life() {
    for pays in [false, true] {
        let s = Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[OWLIN_SHIELDMAGE])
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .build();
        let owlin = s.find_on_battlefield(P0, &OWLIN_SHIELDMAGE).unwrap();
        assert!(s.has_keyword(owlin, Keyword::Flying));
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(owlin)],
            Payment::from_pool(),
        );
        // The ward trigger resolves first and asks for the life.
        let s = if s.pending.is_some() {
            s
        } else {
            resolve_top(&s)
        };
        assert!(s.pending.is_some());
        let s = pay(&s, P1, pays.then(Payment::default));
        let s = if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        };
        assert_eq!(
            s.player(P1).life,
            if pays { 17 } else { 20 },
            "pays: {pays}"
        );
        // Shock deals 2 to a 3/3: it survives either way.
        assert!(s.find_on_battlefield(P0, &OWLIN_SHIELDMAGE).is_some());
        assert_eq!(s.object(owlin).unwrap().damage, if pays { 2 } else { 0 });
    }
}

// ----- Detention Vortex ------------------------------------------------------------------

/// Detention Vortex: the enchanted permanent can't attack, and its
/// activated abilities (mana abilities too) can't be activated.
#[test]
fn detention_vortex_locks_down_a_permanent() {
    let s = Scenario::new()
        .battlefield(P1, &[LLANOWAR_ELVES])
        .hand(P0, &[DETENTION_VORTEX])
        .mana(P0, ManaType::White, 1)
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DETENTION_VORTEX,
        vec![Target::Object(elves)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &DETENTION_VORTEX).is_some());
    assert!(activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_err());
}

/// Detention Vortex: only an opponent may pay {3} to destroy it, as a
/// sorcery.
#[test]
fn detention_vortex_is_destroyed_only_by_an_opponent() {
    let vortex_on_bears = |active: PlayerId, payer: PlayerId| {
        Scenario::new()
            .active_player(active)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .attached(P0, &DETENTION_VORTEX, P1, &GRIZZLY_BEARS)
            .mana(payer, ManaType::Colorless, 3)
            .build()
    };
    let index = |s: &GameState, id: ObjectId| {
        s.object(id)
            .unwrap()
            .card
            .abilities
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap()
    };
    let own = vortex_on_bears(P0, P0);
    let vortex = own.find_on_battlefield(P0, &DETENTION_VORTEX).unwrap();
    assert!(
        activate(
            &own,
            P0,
            vortex,
            index(&own, vortex),
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );
    let theirs = vortex_on_bears(P1, P1);
    let vortex = theirs.find_on_battlefield(P0, &DETENTION_VORTEX).unwrap();
    let s = resolve_top(
        &activate(
            &theirs,
            P1,
            vortex,
            index(&theirs, vortex),
            vec![],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_in_graveyard(P0, &DETENTION_VORTEX).is_some());
}

// ----- Academic Probation ----------------------------------------------------------------

/// Academic Probation, first mode: the opponent can't cast spells with the
/// chosen name; others are fine.
#[test]
fn academic_probation_names_a_card_opponents_cant_cast() {
    let s = Scenario::new()
        .hand(P0, &[ACADEMIC_PROBATION])
        .mana(P0, ManaType::White, 2)
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let card = s.find_in_hand(P0, &ACADEMIC_PROBATION).unwrap();
    let s = act(&s, GameAction::cast(P0, card).mode(0).build());
    let s = resolve_top(&s);
    let s = act(
        &s,
        GameAction::ChooseName {
            player: P0,
            name: "Lightning Bolt".into(),
        },
    );
    let s = act(&s, GameAction::pass(P0));
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    let at_p0 = |card| {
        GameAction::cast(P1, card)
            .targets(vec![Target::Player(P0)])
            .build()
    };
    assert!(apply(&s, at_p0(bolt), &ApplyFlags::NONE).is_err());
    let shock = s.find_in_hand(P1, &SHOCK).unwrap();
    assert!(apply(&s, at_p0(shock), &ApplyFlags::NONE).is_ok());
}

/// Academic Probation, second mode: until P0's next turn, the permanent
/// can't attack or block and its abilities (mana abilities too) can't be
/// activated — still so on the opponent's turn.
#[test]
fn academic_probation_locks_down_a_permanent_until_your_next_turn() {
    let s = Scenario::new()
        .hand(P0, &[ACADEMIC_PROBATION])
        .mana(P0, ManaType::White, 2)
        .battlefield(P1, &[LLANOWAR_ELVES])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let card = s.find_in_hand(P0, &ACADEMIC_PROBATION).unwrap();
    let s = act(
        &s,
        GameAction::cast(P0, card)
            .mode(1)
            .targets(vec![Target::Object(elves)])
            .build(),
    );
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(activate_for_mana(&s, P1, elves, 0, Payment::default(), ManaType::Green).is_err());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P1,
                vec![AttackDeclaration {
                    attacker: elves,
                    target: AttackTarget::Player(P0),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
}

// ----- Mavinda, Students' Advocate -------------------------------------------------------

/// Mavinda: a Giant Growth from the graveyard on P0's own creature costs
/// {G}; on an opponent's it costs {8} more; it's exiled after; once a turn.
#[test]
fn mavinda_recasts_a_spell_cheaply_only_on_your_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[MAVINDA_STUDENTS_ADVOCATE, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .graveyard(P0, &[GIANT_GROWTH, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let mavinda = s
        .find_on_battlefield(P0, &MAVINDA_STUDENTS_ADVOCATE)
        .unwrap();
    assert!(s.has_keyword(mavinda, Keyword::Flying));
    let index = s
        .object(mavinda)
        .unwrap()
        .card
        .abilities
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let growth = s.player(P0).graveyard[0];
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mavinda,
            index,
            vec![Target::Object(growth)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let other = s.player(P0).graveyard[1];
    assert!(
        activate(
            &s,
            P0,
            mavinda,
            index,
            vec![Target::Object(other)],
            Payment::from_pool()
        )
        .is_err(),
        "once each turn"
    );
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    assert!(
        cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(theirs)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            growth,
            vec![Target::Object(mine)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(mine), Some(5));
    assert_eq!(s.player(P0).graveyard.len(), 1, "exiled instead");
}
