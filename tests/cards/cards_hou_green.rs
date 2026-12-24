//! Behaviour tests for the green Hour of Devastation (HOU) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves everything on the stack, stopping at a pending decision.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::Loyalty)
}

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn cycle(s: &GameState, player: PlayerId, card: ObjectId) -> GameState {
    let i = ability_index(s, card, "Cycling");
    settle(&activate(s, player, card, i, vec![], Payment::from_pool()).unwrap())
}

fn desert_named(n: u32) -> CardDefinition {
    CardDefinition::land(
        OracleId::new(format!("hou-g-desert-{n}")),
        &format!("Test Desert {n}"),
    )
    .with_subtypes(&["Desert"])
}

// ----- Ambuscade ---------------------------------------------------------------------------

/// Ambuscade: your creature gets +1/+0, then deals damage equal to its power
/// to target creature an opponent controls.
#[test]
fn ambuscade_pumps_and_bites() {
    let s = Scenario::new()
        .hand(P0, &[AMBUSCADE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &AMBUSCADE,
            vec![Target::Object(bears), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P0,
        &AMBUSCADE,
        vec![Target::Object(bears), Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(3), Some(2)));
    assert_eq!(s.object(angel).unwrap().damage, 3);
    assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_some());
    let _ = lions;
}

// ----- Beneath the Sands -------------------------------------------------------------------

#[test]
fn beneath_the_sands_fetches_a_tapped_basic_and_cycles() {
    let s = Scenario::new()
        .hand(P0, &[BENEATH_THE_SANDS])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &BENEATH_THE_SANDS,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    let land = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(s.object(land).unwrap().tapped);
    let s = Scenario::new()
        .hand(P0, &[BENEATH_THE_SANDS])
        .library(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &BENEATH_THE_SANDS).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

// ----- Bitterbow Sharpshooters / Harrier Naga / Brambleweft Behemoth -----------------------

#[test]
fn bitterbow_sharpshooters_has_reach_and_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BITTERBOW_SHARPSHOOTERS])
        .build();
    let id = s.find_on_battlefield(P0, &BITTERBOW_SHARPSHOOTERS).unwrap();
    assert!(s.has_keyword(id, Keyword::Reach) && s.has_keyword(id, Keyword::Vigilance));
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
}

#[test]
fn vanilla_green_creatures_have_their_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[HARRIER_NAGA, BRAMBLEWEFT_BEHEMOTH])
        .build();
    let naga = s.find_on_battlefield(P0, &HARRIER_NAGA).unwrap();
    let behemoth = s.find_on_battlefield(P0, &BRAMBLEWEFT_BEHEMOTH).unwrap();
    assert_eq!(stats(&s, naga), (Some(3), Some(3)));
    assert_eq!(stats(&s, behemoth), (Some(6), Some(6)));
    assert!(s.has_keyword(behemoth, Keyword::Trample));
}

// ----- Devotee of Strength -----------------------------------------------------------------

#[test]
fn devotee_of_strength_pumps_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[DEVOTEE_OF_STRENGTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let devotee = s.find_on_battlefield(P0, &DEVOTEE_OF_STRENGTH).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, devotee, "+2/+2");
    let s = settle(
        &activate(
            &s,
            P0,
            devotee,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
}

// ----- Dune Diviner ------------------------------------------------------------------------

#[test]
fn dune_diviner_taps_a_desert_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[DUNE_DIVINER])
        .permanent(P0, desert_named(0))
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let diviner = s.find_on_battlefield(P0, &DUNE_DIVINER).unwrap();
    let i = ability_index(&s, diviner, "gain 1 life");
    let s = settle(
        &activate(
            &s,
            P0,
            diviner,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![
                    s.find_on_battlefield_named(P0, "Test Desert 0").unwrap(),
                ])],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert_eq!(s.player(P0).life, 21);
    // Without a Desert it can't be paid.
    let s = Scenario::new()
        .battlefield(P0, &[DUNE_DIVINER, FOREST])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let diviner = s.find_on_battlefield(P0, &DUNE_DIVINER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    assert!(
        activate(
            &s,
            P0,
            diviner,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Tap(vec![forest])],
                ..Payment::from_pool()
            }
        )
        .is_err()
    );
}

// ----- Feral Prowler -----------------------------------------------------------------------

#[test]
fn feral_prowler_draws_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[FERAL_PROWLER])
        .hand(P0, &[MURDER])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let prowler = s.find_on_battlefield(P0, &FERAL_PROWLER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &MURDER,
        vec![Target::Object(prowler)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Hope Tender -------------------------------------------------------------------------

#[test]
fn hope_tender_untaps_a_land_or_two_when_exerted() {
    let s = Scenario::new()
        .battlefield(P0, &[HOPE_TENDER])
        .battlefield_tapped(P0, &[FOREST, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let tender = s.find_on_battlefield(P0, &HOPE_TENDER).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let one = ability_index(&s, tender, "Untap target land");
    let two = ability_index(&s, tender, "Untap two target lands");
    let s1 = settle(
        &activate(
            &s,
            P0,
            tender,
            one,
            vec![Target::Object(forest)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s1.object(forest).unwrap().tapped);
    assert!(
        activate(
            &s,
            P0,
            tender,
            two,
            vec![Target::Object(forest), Target::Object(forest)],
            Payment::from_pool()
        )
        .is_err(),
        "two different lands"
    );
    let s2 = settle(
        &activate(
            &s,
            P0,
            tender,
            two,
            vec![Target::Object(forest), Target::Object(mountain)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s2.object(forest).unwrap().tapped && !s2.object(mountain).unwrap().tapped);
    // Exerted: it stays tapped through your next untap step.
    let s2 = advance_until(&s2, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s2.object(tender).unwrap().tapped);
}

// ----- Hour of Promise ---------------------------------------------------------------------

#[test]
fn hour_of_promise_fetches_two_lands_and_makes_zombies_with_three_deserts() {
    let build = |deserts: u32| {
        let mut sc = Scenario::new()
            .hand(P0, &[HOUR_OF_PROMISE])
            .library(P0, &[FOREST, MOUNTAIN, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 5);
        for n in 0..deserts {
            sc = sc.permanent(P0, desert_named(n));
        }
        sc.build()
    };
    let s = settle(&cast(
        &build(2),
        P0,
        &HOUR_OF_PROMISE,
        vec![],
        Payment::from_pool(),
    ));
    let lands = vec![
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &MOUNTAIN).unwrap(),
    ];
    let s = settle(&choose(&s, P0, lands));
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(count_named(&s, P0, "Zombie Token"), 0);
    let s = settle(&cast(
        &build(3),
        P0,
        &HOUR_OF_PROMISE,
        vec![],
        Payment::from_pool(),
    ));
    let lands = vec![
        find_in_library(&s, P0, &FOREST).unwrap(),
        find_in_library(&s, P0, &MOUNTAIN).unwrap(),
    ];
    let s = settle(&choose(&s, P0, lands));
    assert_eq!(count_named(&s, P0, "Zombie Token"), 2);
}

// ----- Majestic Myriarch -------------------------------------------------------------------

#[test]
fn majestic_myriarch_is_twice_your_creature_count() {
    let s = Scenario::new()
        .battlefield(P0, &[MAJESTIC_MYRIARCH, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let myriarch = s.find_on_battlefield(P0, &MAJESTIC_MYRIARCH).unwrap();
    assert_eq!(stats(&s, myriarch), (Some(6), Some(6)), "it counts itself");
}

/// "At the beginning of each combat, this creature gains flying ... if you
/// control a creature with flying. The same is true for first strike ..."
#[test]
fn majestic_myriarch_borrows_keywords_each_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[MAJESTIC_MYRIARCH, SERRA_ANGEL, ARCHFIEND_OF_IFNIR])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .build();
    let myriarch = s.find_on_battlefield(P0, &MAJESTIC_MYRIARCH).unwrap();
    assert!(!s.has_keyword(myriarch, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(s.has_keyword(myriarch, Keyword::Flying));
    assert!(
        s.has_keyword(myriarch, Keyword::Vigilance),
        "from the Angel"
    );
    assert!(!s.has_keyword(myriarch, Keyword::Haste));
    assert!(!s.has_keyword(myriarch, Keyword::Lifelink));
}

// ----- Nissa's Defeat ----------------------------------------------------------------------

#[test]
fn nissas_defeat_destroys_forests_green_enchantments_and_green_planeswalkers() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_DEFEAT])
        .battlefield(P1, &[FOREST, MOUNTAIN, GLORIOUS_ANTHEM, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let anthem = s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    for bad in [mountain, anthem, bears] {
        assert!(
            try_cast(
                &s,
                P0,
                &NISSAS_DEFEAT,
                vec![Target::Object(bad)],
                Payment::from_pool()
            )
            .is_err(),
            "a Forest, green enchantment or green planeswalker only"
        );
    }
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NISSAS_DEFEAT,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).hand.len(), 0, "not a Nissa: no card");
}

#[test]
fn nissas_defeat_draws_a_card_for_a_nissa() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_DEFEAT])
        .battlefield(P1, &[NISSA_GENESIS_MAGE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let nissa = s.find_on_battlefield(P1, &NISSA_GENESIS_MAGE).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &NISSAS_DEFEAT,
        vec![Target::Object(nissa)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &NISSA_GENESIS_MAGE).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Oasis Ritualist ---------------------------------------------------------------------

#[test]
fn oasis_ritualist_taps_for_one_or_exerts_for_two_of_a_color() {
    let s = Scenario::new().battlefield(P0, &[OASIS_RITUALIST]).build();
    let ritualist = s.find_on_battlefield(P0, &OASIS_RITUALIST).unwrap();
    let one = (0..4)
        .find(|i| {
            activate_for_mana(&s, P0, ritualist, *i, Payment::default(), ManaType::Red).is_ok()
        })
        .expect("the one-mana ability");
    let after =
        activate_for_mana(&s, P0, ritualist, one, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(after.player(P0).mana_pool.total(), 1);
    // The exert ability makes two mana of one colour.
    let two = (0..4)
        .filter(|i| *i != one)
        .find(|i| {
            activate_for_mana(&s, P0, ritualist, *i, Payment::default(), ManaType::Green).is_ok()
        })
        .expect("the exert ability");
    let after =
        activate_for_mana(&s, P0, ritualist, two, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Green), 2);
    // Exerted: no untap next untap step.
    let s = Scenario::new()
        .battlefield(P0, &[OASIS_RITUALIST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ritualist = s.find_on_battlefield(P0, &OASIS_RITUALIST).unwrap();
    let s = activate_for_mana(&s, P0, ritualist, two, Payment::default(), ManaType::Green).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert!(s.object(ritualist).unwrap().tapped);
}

// ----- Pride Sovereign ---------------------------------------------------------------------

#[test]
fn pride_sovereign_grows_for_each_other_cat_and_makes_lifelink_cats() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIDE_SOVEREIGN, SACRED_CAT])
        .battlefield(P1, &[SACRED_CAT])
        .mana(P0, ManaType::White, 1)
        .build();
    let sovereign = s.find_on_battlefield(P0, &PRIDE_SOVEREIGN).unwrap();
    assert_eq!(stats(&s, sovereign), (Some(3), Some(3)), "only your Cats");
    let i = ability_index(&s, sovereign, "Exert this creature");
    let s = settle(&activate(&s, P0, sovereign, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(count_named(&s, P0, "Cat Token"), 2);
    assert_eq!(stats(&s, sovereign), (Some(5), Some(5)));
    let cat = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Cat Token" && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert!(s.has_keyword(cat, Keyword::Lifelink));
}

// ----- Quarry Beetle -----------------------------------------------------------------------

#[test]
fn quarry_beetle_may_return_a_land_card_from_your_graveyard() {
    for (answer, back) in [(1, true), (0, false)] {
        let s = Scenario::new()
            .hand(P0, &[QUARRY_BEETLE])
            .graveyard(P0, &[FOREST, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 5)
            .build();
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(&s, P0, &QUARRY_BEETLE, vec![], Payment::from_pool()));
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![Target::Object(bears)]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "a land card"
        );
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(forest)]));
        let s = option(&s, P0, answer);
        assert_eq!(s.find_on_battlefield(P0, &FOREST).is_some(), back);
    }
}

// ----- Rampaging Hippo ---------------------------------------------------------------------

#[test]
fn rampaging_hippo_tramples_and_cycles() {
    let s = Scenario::new().battlefield(P0, &[RAMPAGING_HIPPO]).build();
    let id = s.find_on_battlefield(P0, &RAMPAGING_HIPPO).unwrap();
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(stats(&s, id), (Some(5), Some(6)));
    let s = Scenario::new()
        .hand(P0, &[RAMPAGING_HIPPO])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let card = s.find_in_hand(P0, &RAMPAGING_HIPPO).unwrap();
    let s = cycle(&s, P0, card);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Ramunap Excavator -------------------------------------------------------------------

#[test]
fn ramunap_excavator_lets_you_play_lands_from_your_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[RAMUNAP_EXCAVATOR])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[MOUNTAIN])
        .build();
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let theirs = s.find_in_graveyard(P1, &MOUNTAIN).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, theirs).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Ramunap Hydra -----------------------------------------------------------------------

/// Ramunap Hydra: +1/+1 for controlling a Desert and +1/+1 for a Desert card
/// in your graveyard: both together make +2/+2.
#[test]
fn ramunap_hydra_rewards_both_desert_conditions() {
    let build = |bf: bool, gy: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[RAMUNAP_HYDRA]);
        if bf {
            sc = sc.permanent(P0, desert_named(1));
        }
        if gy {
            sc = sc.card_in_graveyard(P0, desert_named(2));
        }
        let s = sc.build();
        let id = s.find_on_battlefield(P0, &RAMUNAP_HYDRA).unwrap();
        (stats(&s, id), s.has_keyword(id, Keyword::Reach))
    };
    assert_eq!(build(false, false).0, (Some(3), Some(3)));
    assert_eq!(build(true, false).0, (Some(4), Some(4)));
    assert_eq!(build(false, true).0, (Some(4), Some(4)));
    assert_eq!(build(true, true), ((Some(5), Some(5)), true));
}

// ----- Rhonas's Last Stand -----------------------------------------------------------------

#[test]
fn rhonass_last_stand_makes_a_snake_and_freezes_your_lands() {
    let s = Scenario::new()
        .hand(P0, &[RHONASS_LAST_STAND, FOREST])
        .battlefield_tapped(P0, &[MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &RHONASS_LAST_STAND,
        vec![],
        Payment::from_pool(),
    ));
    let snake = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Snake Token" && o.card.is_token)
        .map(|o| o.id)
        .unwrap();
    assert_eq!(stats(&s, snake), (Some(5), Some(4)));
    let s = play_land(&s, P0, &FOREST);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = activate(&s, P0, forest, 0, vec![], Payment::default()).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert!(s.object(mountain).unwrap().tapped);
    assert!(s.object(forest).unwrap().tapped, "a later land too");
}

// ----- Sidewinder Naga ---------------------------------------------------------------------

#[test]
fn sidewinder_naga_gains_trample_and_power_with_a_desert() {
    let build = |bf: bool, gy: bool| {
        let mut sc = Scenario::new().battlefield(P0, &[SIDEWINDER_NAGA]);
        if bf {
            sc = sc.permanent(P0, desert_named(1));
        }
        if gy {
            sc = sc.card_in_graveyard(P0, desert_named(2));
        }
        let s = sc.build();
        let id = s.find_on_battlefield(P0, &SIDEWINDER_NAGA).unwrap();
        (stats(&s, id), s.has_keyword(id, Keyword::Trample))
    };
    assert_eq!(build(false, false), ((Some(3), Some(2)), false));
    assert_eq!(build(true, false), ((Some(4), Some(2)), true));
    assert_eq!(build(false, true), ((Some(4), Some(2)), true));
    assert_eq!(
        build(true, true),
        ((Some(4), Some(2)), true),
        "no double bonus"
    );
}

// ----- Sifter Wurm -------------------------------------------------------------------------

#[test]
fn sifter_wurm_scries_and_gains_life_equal_to_the_top_cards_mana_value() {
    let s = Scenario::new()
        .hand(P0, &[SIFTER_WURM])
        .library(P0, &[SERRA_ANGEL, FOREST, FOREST])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(&s, P0, &SIFTER_WURM, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
    let s = keep_all(&s);
    let s = settle(&s);
    assert_eq!(s.player(P0).life, 25, "Serra Angel is mana value 5");
    let wurm = s.find_on_battlefield(P0, &SIFTER_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Trample));
}

// ----- Tenacious Hunter --------------------------------------------------------------------

#[test]
fn tenacious_hunter_gets_vigilance_and_deathtouch_while_any_creature_has_a_counter() {
    let s = Scenario::new().battlefield(P0, &[TENACIOUS_HUNTER]).build();
    let hunter = s.find_on_battlefield(P0, &TENACIOUS_HUNTER).unwrap();
    assert!(!s.has_keyword(hunter, Keyword::Vigilance));
    assert!(!s.has_keyword(hunter, Keyword::Deathtouch));
    let s = Scenario::new()
        .battlefield(P0, &[TENACIOUS_HUNTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .counters(P1, &SERRA_ANGEL, CounterKind::MinusOneMinusOne, 1)
        .build();
    let hunter = s.find_on_battlefield(P0, &TENACIOUS_HUNTER).unwrap();
    assert!(
        s.has_keyword(hunter, Keyword::Vigilance),
        "any player's creature"
    );
    assert!(s.has_keyword(hunter, Keyword::Deathtouch));
}

// ----- Uncage the Menagerie ----------------------------------------------------------------

#[test]
fn uncage_the_menagerie_finds_x_creatures_with_different_names_and_mana_value_x() {
    let s = Scenario::new()
        .hand(P0, &[UNCAGE_THE_MENAGERIE])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                BEAR_CUB,
                SAVANNAH_LIONS,
                SERRA_ANGEL,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = cast_x(
        &s,
        P0,
        &UNCAGE_THE_MENAGERIE,
        vec![],
        2,
        Payment::from_pool(),
    );
    let s = settle(&s);
    let bears: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Grizzly Bears")
        .collect();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    // Two cards with the same name aren't allowed together.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![bears[0], bears[1]]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears[0], cub]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(
        find_in_library(&s, P0, &SAVANNAH_LIONS).is_some(),
        "mana value 1"
    );
    assert!(
        find_in_library(&s, P0, &SERRA_ANGEL).is_some(),
        "mana value 5"
    );
}

// ----- Nissa, Genesis Mage -----------------------------------------------------------------

#[test]
fn nissa_genesis_mage_untaps_creatures_and_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_GENESIS_MAGE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS, FOREST, MOUNTAIN])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_GENESIS_MAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, nissa, "Untap up to two");
    let s = settle(
        &activate(
            &s,
            P0,
            nissa,
            i,
            vec![
                Target::Object(bears),
                Target::Object(lions),
                Target::Object(forest),
            ],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(!s.object(bears).unwrap().tapped && !s.object(lions).unwrap().tapped);
    assert!(!s.object(forest).unwrap().tapped);
    assert_eq!(loyalty(&s, nissa), 7);
}

#[test]
fn nissa_genesis_mage_pumps_and_digs() {
    let s = Scenario::new()
        .battlefield(P0, &[NISSA_GENESIS_MAGE, GRIZZLY_BEARS])
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_GENESIS_MAGE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, nissa, "+5/+5");
    let s = settle(
        &activate(
            &s,
            P0,
            nissa,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(stats(&s, bears), (Some(7), Some(7)));

    let s = Scenario::new()
        .battlefield(P0, &[NISSA_GENESIS_MAGE])
        .counters(P0, &NISSA_GENESIS_MAGE, CounterKind::Loyalty, 5)
        .library(
            P0,
            &[GRIZZLY_BEARS, FOREST, LIGHTNING_BOLT, SERRA_ANGEL, MOUNTAIN],
        )
        .build();
    let nissa = s.find_on_battlefield(P0, &NISSA_GENESIS_MAGE).unwrap();
    let i = ability_index(&s, nissa, "Look at the top ten");
    let s = settle(&activate(&s, P0, nissa, i, vec![], Payment::default()).unwrap());
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![bears, forest]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert!(
        find_in_library(&s, P0, &LIGHTNING_BOLT).is_some(),
        "the rest go to the bottom"
    );
}

// ----- Avid Reclaimer ----------------------------------------------------------------------

#[test]
fn avid_reclaimer_makes_green_or_blue_and_gains_life_with_a_nissa() {
    let s = Scenario::new().battlefield(P0, &[AVID_RECLAIMER]).build();
    let reclaimer = s.find_on_battlefield(P0, &AVID_RECLAIMER).unwrap();
    let s = activate_for_mana(&s, P0, reclaimer, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(s.player(P0).life, 20);
    let s = Scenario::new()
        .battlefield(P0, &[AVID_RECLAIMER, NISSA_GENESIS_MAGE])
        .build();
    let reclaimer = s.find_on_battlefield(P0, &AVID_RECLAIMER).unwrap();
    let s = activate_for_mana(&s, P0, reclaimer, 0, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s.player(P0).life, 22);
}

// ----- Nissa's Encouragement ---------------------------------------------------------------

#[test]
fn nissas_encouragement_finds_the_named_cards_in_library_and_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[NISSAS_ENCOURAGEMENT])
        .library(P0, &[FOREST, FOREST, GRIZZLY_BEARS])
        .graveyard(P0, &[BRAMBLEWEFT_BEHEMOTH, NISSA_GENESIS_MAGE])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &NISSAS_ENCOURAGEMENT,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let behemoth = s.find_in_graveyard(P0, &BRAMBLEWEFT_BEHEMOTH).unwrap();
    let nissa = s.find_in_graveyard(P0, &NISSA_GENESIS_MAGE).unwrap();
    // One of each name only.
    let s = choose(&s, P0, vec![forest, behemoth, nissa]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &BRAMBLEWEFT_BEHEMOTH).is_some());
    assert!(s.find_in_hand(P0, &NISSA_GENESIS_MAGE).is_some());
    assert!(
        find_in_library(&s, P0, &FOREST).is_some(),
        "the other Forest stays"
    );
}

// ----- Exert as it attacks (rule 701.43d) -----

/// Rhonas's Stalwart: exerted, +1/+1, and creatures with power 2 or less
/// can't block it this turn.
#[test]
fn rhonass_stalwart_exerts_past_small_blockers() {
    let s = at_declare_attackers(
        &Scenario::new()
            .battlefield(P0, &[RHONASS_STALWART])
            .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build(),
    );
    let id = s.find_on_battlefield(P0, &RHONASS_STALWART).unwrap();
    let s = resolve_top(&attack_exerting(&s, P0, &[id], &[id], P1));
    assert_eq!((s.power(id), s.toughness(id)), (Some(3), Some(3)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: id,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(bears).is_err());
    assert!(try_block(giant).is_ok());
}

// ----- Eternalize (rule 702.129) and afflict (rule 702.130) -----

/// Resilient Khenra: entering, you may give a creature +X/+X, X its power;
/// the eternalized 4/4 gives +4/+4.
#[test]
fn resilient_khenra_pumps_by_its_power() {
    let s = Scenario::new()
        .graveyard(P0, &[RESILIENT_KHENRA])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = activate_from_graveyard(
        &s,
        P0,
        &RESILIENT_KHENRA,
        "Eternalize",
        Payment::from_pool(),
    );
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    let s = if s.pending.is_some() {
        option(&s, P0, 1)
    } else {
        s
    };
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(6), Some(6)));
}

/// Ruling: "If one of those creatures has one or more variants of the listed
/// keywords (for example, hexproof from white), this creature gains those
/// specific variants."
#[test]
fn majestic_myriarch_gains_hexproof_from_a_quality() {
    let s = Scenario::new()
        .battlefield(P0, &[MAJESTIC_MYRIARCH, KNIGHT_OF_GRACE])
        .build();
    let myriarch = s.find_on_battlefield(P0, &MAJESTIC_MYRIARCH).unwrap();
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
    }));
    assert!(s.has_keyword(myriarch, Keyword::FirstStrike));
    assert!(!s.has_keyword(myriarch, Keyword::Hexproof));
    assert!(
        s.abilities_of(myriarch)
            .iter()
            .any(|a| matches!(a, Ability::HexproofFrom(_)))
    );
}
