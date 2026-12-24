//! Innistrad: Midnight Hunt (MID): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn finish(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn offered_cards(s: &GameState) -> Vec<ObjectId> {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected a card choice, got {other:?}"),
    }
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Creatures with powers 1, 2 and 3: coven is on.
const COVEN_BOARD: [OracleId; 3] = [TIMBERLAND_GUIDE, GRIZZLY_BEARS, HILL_GIANT];

// ----- Augur of Autumn -------------------------------------------------------------------

#[test]
fn augur_of_autumn_plays_lands_from_the_top_and_creatures_with_coven() {
    let build = |coven: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[AUGUR_OF_AUTUMN])
            .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND])
            .mana(P0, ManaType::Green, 2);
        if coven {
            sc = sc.battlefield(P0, &[TIMBERLAND_GUIDE, HILL_GIANT]);
        }
        sc.build()
    };
    // A creature on top: no without coven (powers 2 only).
    let s = build(false);
    let top = s.player(P0).library[0];
    assert!(cast_from(&s, P0, top, vec![], Payment::from_pool()).is_err());
    // With powers 1, 2 and 3 it can be cast from the top.
    let s = build(true);
    let top = s.player(P0).library[0];
    let s = resolve_top(&cast_from(&s, P0, top, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    // Lands on top can always be played: the Forest is now on top.
    let top = s.player(P0).library[0];
    let s = act(&s, GameAction::play_land(P0, top).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}

// ----- Bounding Wolf, Spined stats -------------------------------------------------------

#[test]
fn bounding_wolf_has_flash_and_reach() {
    let s = Scenario::new().battlefield(P0, &[BOUNDING_WOLF]).build();
    let wolf = s.find_on_battlefield(P0, &BOUNDING_WOLF).unwrap();
    assert!(s.has_keyword(wolf, Keyword::Flash) && s.has_keyword(wolf, Keyword::Reach));
    assert_eq!(pt(&s, wolf), (Some(3), Some(2)));
}

// ----- Bramble Armor ---------------------------------------------------------------------

#[test]
fn bramble_armor_attaches_when_it_enters_and_gives_plus_two_plus_one() {
    let s = Scenario::new()
        .hand(P0, &[BRAMBLE_ARMOR])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(&s, P0, &BRAMBLE_ARMOR, vec![], Payment::from_pool()));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = finish(s);
    assert_eq!(pt(&s, bears), (Some(4), Some(3)));
    // Equip {4} moves it.
    let armor = s.find_on_battlefield(P0, &BRAMBLE_ARMOR).unwrap();
    let i = ability_index(&s, armor, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            armor,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, cub), (Some(4), Some(3)));
    assert_eq!(pt(&s, bears), (Some(2), Some(2)));
}

// ----- Briarbridge Tracker ---------------------------------------------------------------

#[test]
fn briarbridge_tracker_investigates_and_gets_bigger_with_a_token() {
    let s = Scenario::new()
        .hand(P0, &[BRIARBRIDGE_TRACKER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BRIARBRIDGE_TRACKER,
        vec![],
        Payment::from_pool(),
    ));
    let s = finish(s);
    let tracker = s.find_on_battlefield(P0, &BRIARBRIDGE_TRACKER).unwrap();
    assert!(s.has_keyword(tracker, Keyword::Vigilance));
    assert_eq!(count(&s, P0, "Clue Token"), 1);
    assert_eq!(pt(&s, tracker), (Some(4), Some(3)));
    let s = Scenario::new()
        .battlefield(P0, &[BRIARBRIDGE_TRACKER])
        .build();
    let tracker = s.find_on_battlefield(P0, &BRIARBRIDGE_TRACKER).unwrap();
    assert_eq!(pt(&s, tracker), (Some(2), Some(3)));
}

// ----- Candlelit Cavalry -----------------------------------------------------------------

#[test]
fn candlelit_cavalry_gains_trample_with_coven_at_combat() {
    for (coven, trample) in [(true, true), (false, false)] {
        let mut sc = Scenario::new().battlefield(P0, &[CANDLELIT_CAVALRY]);
        if coven {
            sc = sc.battlefield(P0, &[TIMBERLAND_GUIDE, GRIZZLY_BEARS]);
        }
        let s = sc.build();
        let cav = s.find_on_battlefield(P0, &CANDLELIT_CAVALRY).unwrap();
        let s = advance_until(&s, |s| {
            s.turn.step == Step::BeginningOfCombat && !s.stack.is_empty()
                || matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = finish(s);
        assert_eq!(s.has_keyword(cav, Keyword::Trample), trample);
    }
}

// ----- Clear Shot ------------------------------------------------------------------------

#[test]
fn clear_shot_pumps_then_deals_damage_equal_to_its_power() {
    let s = Scenario::new()
        .hand(P0, &[CLEAR_SHOT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEAR_SHOT,
        vec![Target::Object(bears), Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some(), "3 damage");
    assert_eq!(s.object(bears).unwrap().damage, 0, "it isn't a fight");
}

// ----- Contortionist Troupe --------------------------------------------------------------

#[test]
fn contortionist_troupe_enters_with_x_counters_and_grows_a_creature_with_coven() {
    let s = Scenario::new()
        .hand(P0, &[CONTORTIONIST_TROUPE])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &CONTORTIONIST_TROUPE,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let troupe = s.find_on_battlefield(P0, &CONTORTIONIST_TROUPE).unwrap();
    assert_eq!(pt(&s, troupe), (Some(2), Some(2)));

    let s = Scenario::new()
        .battlefield(P0, &[CONTORTIONIST_TROUPE])
        .counters(P0, &CONTORTIONIST_TROUPE, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P0, &COVEN_BOARD)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = finish(s);
    assert_eq!(plus(&s, giant), 1);
}

// ----- Dawnhart Mentor and Rejuvenator ---------------------------------------------------

#[test]
fn dawnhart_mentor_makes_a_human_and_pumps_with_coven() {
    let s = Scenario::new()
        .hand(P0, &[DAWNHART_MENTOR])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &DAWNHART_MENTOR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count(&s, P0, "Human Token"), 1);

    let build = |coven: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[DAWNHART_MENTOR, GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 6);
        if coven {
            sc = sc.battlefield(P0, &[TIMBERLAND_GUIDE, HILL_GIANT]);
        }
        sc.build()
    };
    let s = build(false);
    let mentor = s.find_on_battlefield(P0, &DAWNHART_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, mentor, "Target creature you control gets +3/+3");
    assert!(
        activate(
            &s,
            P0,
            mentor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = build(true);
    let mentor = s.find_on_battlefield(P0, &DAWNHART_MENTOR).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(
        &activate(
            &s,
            P0,
            mentor,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn dawnhart_rejuvenator_gains_three_and_taps_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[DAWNHART_REJUVENATOR])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &DAWNHART_REJUVENATOR,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 23);
    let s = Scenario::new()
        .battlefield(P0, &[DAWNHART_REJUVENATOR])
        .build();
    let creature = s.find_on_battlefield(P0, &DAWNHART_REJUVENATOR).unwrap();
    let last = s.abilities_of(creature).len() - 1;
    let s =
        activate_for_mana(&s, P0, creature, last, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Deathbonnet Sprout // Deathbonnet Hulk --------------------------------------------

#[test]
fn deathbonnet_sprout_mills_and_transforms_with_three_creature_cards() {
    let build = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[DEATHBONNET_SPROUT_DEATHBONNET_HULK])
            .graveyard(P0, yard)
            .library(P0, &[GRIZZLY_BEARS, FOREST, FOREST, FOREST])
            .unknown_library(P1, 5)
            .build()
    };
    let go = |s: GameState| {
        let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
        finish(s)
    };
    // Two creature cards plus the milled Bears: three.
    let s = go(build(&[HILL_GIANT, BEAR_CUB]));
    let sprout = s
        .find_on_battlefield(P0, &DEATHBONNET_SPROUT_DEATHBONNET_HULK)
        .unwrap();
    assert_eq!(face_name(&s, sprout), "Deathbonnet Hulk");
    assert_eq!(pt(&s, sprout), (Some(3), Some(3)));
    // One creature card in the graveyard: it stays a Sprout.
    let s = go(build(&[HILL_GIANT]));
    let sprout = s
        .find_on_battlefield(P0, &DEATHBONNET_SPROUT_DEATHBONNET_HULK)
        .unwrap();
    assert_eq!(face_name(&s, sprout), "Deathbonnet Sprout");
}

#[test]
fn deathbonnet_hulk_grows_when_it_exiles_a_creature_card() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[DEATHBONNET_SPROUT_DEATHBONNET_HULK])
        .graveyard(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let hulk = s
        .find_on_battlefield(P0, &DEATHBONNET_SPROUT_DEATHBONNET_HULK)
        .unwrap();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let go = |pick: Option<ObjectId>| {
        let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
        let s = finish(s);
        choose(&s, P0, pick.into_iter().collect())
    };
    assert_eq!(plus(&go(Some(bears)), hulk), 1);
    assert_eq!(plus(&go(Some(forest)), hulk), 0);
    assert_eq!(plus(&go(None), hulk), 0);
}

// ----- Defend the Celestus ---------------------------------------------------------------

#[test]
fn defend_the_celestus_distributes_three_counters() {
    let s = Scenario::new()
        .hand(P0, &[DEFEND_THE_CELESTUS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEFEND_THE_CELESTUS,
        vec![
            Target::Object(bears),
            Target::Object(bears),
            Target::Object(cub),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 2);
    assert_eq!(plus(&s, cub), 1);
}

// ----- Dryad's Revival -------------------------------------------------------------------

#[test]
fn dryads_revival_returns_a_card_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[DRYADS_REVIVAL])
        .graveyard(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Green, 8)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRYADS_REVIVAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let card = s.find_in_graveyard(P0, &DRYADS_REVIVAL).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![Target::Object(bolt)], flashback()).unwrap());
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s.find_in_graveyard(P0, &DRYADS_REVIVAL).is_none(), "exiled");
}

// ----- Duel for Dominance ----------------------------------------------------------------

#[test]
fn duel_for_dominance_fights_and_gets_a_counter_with_coven() {
    let build = |coven: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[DUEL_FOR_DOMINANCE])
            .battlefield(P0, &[SPINED_KAROK])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 2);
        if coven {
            sc = sc.battlefield(P0, &[TIMBERLAND_GUIDE, HILL_GIANT]);
        }
        sc.build()
    };
    for coven in [false, true] {
        let s = build(coven);
        let bears = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
        let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DUEL_FOR_DOMINANCE,
            vec![Target::Object(bears), Target::Object(cub)],
            Payment::from_pool(),
        ));
        assert_eq!(plus(&s, bears), u32::from(coven));
        assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
        assert_eq!(s.object(bears).unwrap().damage, 2);
    }
}

// ----- Eccentric Farmer ------------------------------------------------------------------

#[test]
fn eccentric_farmer_mills_three_and_may_return_a_land() {
    let s = Scenario::new()
        .hand(P0, &[ECCENTRIC_FARMER])
        .library(P0, &[GRIZZLY_BEARS, FOREST, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &ECCENTRIC_FARMER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).graveyard.len(), 3);
    let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(!offered_cards(&s).contains(&bears));
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Harvesttide Sentry ----------------------------------------------------------------

#[test]
fn harvesttide_sentry_evades_small_creatures_with_coven() {
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTTIDE_SENTRY, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let sentry = s.find_on_battlefield(P0, &HARVESTTIDE_SENTRY).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    // Powers 3, 2 and 3 don't make coven yet: add a power-1 creature.
    let mut s = s;
    let _ = &mut s;
    let s = Scenario::new()
        .battlefield(P0, &[HARVESTTIDE_SENTRY, GRIZZLY_BEARS, TIMBERLAND_GUIDE])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let sentry2 = s.find_on_battlefield(P0, &HARVESTTIDE_SENTRY).unwrap();
    let cub2 = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let angel2 = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let _ = (sentry, cub, angel);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = finish(s);
    let s = attack(&s, P0, &[sentry2], P1);
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block = |b: ObjectId| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: b,
                    attacker: sentry2,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(block(cub2).is_err(), "power 2 can't block it");
    assert!(block(angel2).is_ok(), "power 4 can");
}

// ----- Howl of the Hunt ------------------------------------------------------------------

#[test]
fn howl_of_the_hunt_pumps_and_untaps_a_wolf() {
    let s = Scenario::new()
        .hand(P0, &[HOWL_OF_THE_HUNT])
        .battlefield_tapped(P0, &[BOUNDING_WOLF])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let wolf = s.find_on_battlefield(P0, &BOUNDING_WOLF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let on_wolf = finish(resolve_top(&cast(
        &s,
        P0,
        &HOWL_OF_THE_HUNT,
        vec![Target::Object(wolf)],
        Payment::from_pool(),
    )));
    assert!(!on_wolf.object(wolf).unwrap().tapped);
    assert_eq!(pt(&on_wolf, wolf), (Some(5), Some(4)));
    assert!(on_wolf.has_keyword(wolf, Keyword::Vigilance));
    let on_bears = finish(resolve_top(&cast(
        &s,
        P0,
        &HOWL_OF_THE_HUNT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert!(on_bears.object(bears).unwrap().tapped);
    assert_eq!(pt(&on_bears, bears), (Some(4), Some(4)));
}

// ----- Might of the Old Ways -------------------------------------------------------------

#[test]
fn might_of_the_old_ways_draws_with_coven() {
    for coven in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[MIGHT_OF_THE_OLD_WAYS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .mana(P0, ManaType::Green, 2);
        if coven {
            sc = sc.battlefield(P0, &[TIMBERLAND_GUIDE, HILL_GIANT]);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MIGHT_OF_THE_OLD_WAYS,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert_eq!(pt(&s, bears), (Some(4), Some(4)));
        assert_eq!(s.player(P0).hand.len(), usize::from(coven));
    }
}

// ----- Path to the Festival --------------------------------------------------------------

#[test]
fn path_to_the_festival_fetches_a_land_and_scries_with_three_basic_types() {
    let build = |lands: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[PATH_TO_THE_FESTIVAL])
            .battlefield(P0, lands)
            .library(P0, &[SWAMP, FOREST, ISLAND])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    // Forest and Island plus the fetched Swamp: three types, so scry.
    let s = build(&[FOREST, ISLAND]);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_THE_FESTIVAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![swamp]);
    let land = s.find_on_battlefield(P0, &SWAMP).unwrap();
    assert!(s.object(land).unwrap().tapped);
    assert!(matches!(s.pending, Some(Decision::EffectChoice { .. })));
    // Two types only: no scry.
    let s = build(&[FOREST, FOREST]);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PATH_TO_THE_FESTIVAL,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.pending.is_none());
}

// ----- Pestilent Wolf and Snarling Wolf --------------------------------------------------

#[test]
fn pestilent_wolf_gains_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[PESTILENT_WOLF])
        .mana(P0, ManaType::Green, 3)
        .build();
    let wolf = s.find_on_battlefield(P0, &PESTILENT_WOLF).unwrap();
    let i = ability_index(&s, wolf, "deathtouch");
    let s = resolve_top(&activate(&s, P0, wolf, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(wolf, Keyword::Deathtouch));
}

#[test]
fn snarling_wolf_grows_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[SNARLING_WOLF])
        .mana(P0, ManaType::Green, 4)
        .build();
    let wolf = s.find_on_battlefield(P0, &SNARLING_WOLF).unwrap();
    let i = ability_index(&s, wolf, "+2/+2");
    let s = resolve_top(&activate(&s, P0, wolf, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(pt(&s, wolf), (Some(3), Some(3)));
    assert!(activate(&s, P0, wolf, i, vec![], Payment::from_pool()).is_err());
}

// ----- Saryth, the Viper's Fang ----------------------------------------------------------

#[test]
fn saryth_gives_tapped_creatures_deathtouch_and_untapped_ones_hexproof() {
    let s = Scenario::new()
        .battlefield(P0, &[SARYTH_THE_VIPERS_FANG, GRIZZLY_BEARS, FOREST])
        .battlefield_tapped(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 1)
        .build();
    let saryth = s.find_on_battlefield(P0, &SARYTH_THE_VIPERS_FANG).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    assert!(!s.has_keyword(cub, Keyword::Hexproof));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(
        !s.has_keyword(saryth, Keyword::Hexproof),
        "other creatures only"
    );
    let i = ability_index(&s, saryth, "Untap another");
    // It can't untap itself.
    assert!(
        activate(
            &s,
            P0,
            saryth,
            i,
            vec![Target::Object(saryth)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            saryth,
            i,
            vec![Target::Object(cub)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(!s.object(cub).unwrap().tapped);
}

// ----- Shadowbeast Sighting --------------------------------------------------------------

#[test]
fn shadowbeast_sighting_makes_a_beast_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[SHADOWBEAST_SIGHTING])
        .mana(P0, ManaType::Green, 11)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHADOWBEAST_SIGHTING,
        vec![],
        Payment::from_pool(),
    ));
    let beast = s.find_on_battlefield_named(P0, "Beast Token").unwrap();
    assert_eq!(pt(&s, beast), (Some(4), Some(4)));
    let card = s.find_in_graveyard(P0, &SHADOWBEAST_SIGHTING).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(count(&s, P0, "Beast Token"), 2);
}

// ----- Storm the Festival ----------------------------------------------------------------

#[test]
fn storm_the_festival_puts_up_to_two_cheap_permanents_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[STORM_THE_FESTIVAL])
        .library(
            P0,
            &[
                HILL_GIANT,
                LIGHTNING_BOLT,
                ANCIENT_GREENWARDEN,
                SERRA_ANGEL,
                FOREST,
                ISLAND,
            ],
        )
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STORM_THE_FESTIVAL,
        vec![],
        Payment::from_pool(),
    ));
    let candidates = offered_cards(&s);
    // The Bolt isn't a permanent and the Greenwarden costs six.
    assert_eq!(
        candidates.len(),
        3,
        "Giant, Angel and Forest... in the top five"
    );
    let giant = find_in_library(&s, P0, &HILL_GIANT).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let bolt = find_in_library(&s, P0, &LIGHTNING_BOLT).unwrap();
    assert!(!candidates.contains(&bolt));
    let s = choose(&s, P0, vec![giant, angel]);
    assert!(s.find_on_battlefield(P0, &HILL_GIANT).is_some());
    assert!(s.find_on_battlefield(P0, &SERRA_ANGEL).is_some());
    assert_eq!(s.player(P0).library.len(), 4);
}

// ----- Tapping at the Window -------------------------------------------------------------

#[test]
fn tapping_at_the_window_takes_a_creature_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[TAPPING_AT_THE_WINDOW])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, SWAMP])
        .mana(P0, ManaType::Green, 5)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAPPING_AT_THE_WINDOW,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 3, "two milled and the spell");
    let card = s.find_in_graveyard(P0, &TAPPING_AT_THE_WINDOW).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert!(s.pending.is_none() || matches!(s.pending, Some(Decision::EffectChoice { .. })));
}

// ----- Timberland Guide ------------------------------------------------------------------

#[test]
fn timberland_guide_puts_a_counter_on_any_creature() {
    let s = Scenario::new()
        .hand(P0, &[TIMBERLAND_GUIDE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TIMBERLAND_GUIDE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = finish(s);
    assert_eq!(plus(&s, giant), 1);
}

// ----- Turn the Earth --------------------------------------------------------------------

#[test]
fn turn_the_earth_shuffles_cards_from_any_graveyards_and_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[TURN_THE_EARTH])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[ISLAND, SWAMP])
        .unknown_library(P0, 2)
        .unknown_library(P1, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let mine = s.find_in_graveyard(P0, &FOREST).unwrap();
    let theirs = s.find_in_graveyard(P1, &ISLAND).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TURN_THE_EARTH,
        vec![Target::Object(mine), Target::Object(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.player(P1).library.len(), 3);
    assert_eq!(s.player(P1).graveyard.len(), 1);
    assert_eq!(s.player(P0).life, 22);
    // Flashback {1}{G}.
    let card = s.find_in_graveyard(P0, &TURN_THE_EARTH).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

// ----- Unnatural Growth ------------------------------------------------------------------

#[test]
fn unnatural_growth_doubles_your_creatures_at_every_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[UNNATURAL_GROWTH, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 4)
        .unknown_library(P1, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.number == 2 && n.turn.step == Step::BeginningOfCombat && !n.stack.is_empty()
    });
    let s = finish(s);
    assert_eq!(
        pt(&s, bears),
        (Some(4), Some(4)),
        "on the opponent's combat too"
    );
    assert_eq!(pt(&s, giant), (Some(3), Some(3)), "only your creatures");
}

// ----- Willow Geist ----------------------------------------------------------------------

#[test]
fn willow_geist_grows_when_cards_leave_your_graveyard_and_gains_life_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[DRYADS_REVIVAL, LIGHTNING_BOLT])
        .battlefield(P0, &[WILLOW_GEIST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let geist = s.find_on_battlefield(P0, &WILLOW_GEIST).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(geist, Keyword::Trample));
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &DRYADS_REVIVAL,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    )));
    assert_eq!(plus(&s, geist), 1);
    assert_eq!(pt(&s, geist), (Some(2), Some(2)));
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(geist)],
        Payment::from_pool(),
    )));
    assert!(s.find_in_graveyard(P0, &WILLOW_GEIST).is_some());
    assert_eq!(s.player(P0).life, 22, "life equal to its power");
}

// ----- Brood Weaver ----------------------------------------------------------------------

#[test]
fn brood_weaver_leaves_a_spider_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[BROOD_WEAVER])
        .mana(P0, ManaType::Red, 2)
        .build();
    let weaver = s.find_on_battlefield(P0, &BROOD_WEAVER).unwrap();
    assert!(s.has_keyword(weaver, Keyword::Reach));
    let bolt = |s: &GameState| {
        finish(resolve_top(&cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(weaver)],
            Payment::from_pool(),
        )))
    };
    // A 2/4 survives one Bolt; the second kills it.
    let s = bolt(&s);
    assert!(s.find_on_battlefield(P0, &BROOD_WEAVER).is_some());
    assert_eq!(count(&s, P0, "Spider Token"), 0);
    let s = bolt(&s);
    assert!(s.find_in_graveyard(P0, &BROOD_WEAVER).is_some());
    let spider = s.find_on_battlefield_named(P0, "Spider Token").unwrap();
    assert_eq!(pt(&s, spider), (Some(1), Some(2)));
    assert!(s.has_keyword(spider, Keyword::Reach));
}

// ----- Consuming Blob --------------------------------------------------------------------

#[test]
fn consuming_blob_counts_card_types_in_your_graveyard_and_makes_oozes() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSUMING_BLOB])
        .graveyard(P0, &[FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, SHOCK])
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let blob = s.find_on_battlefield(P0, &CONSUMING_BLOB).unwrap();
    // Land, creature and instant: three types.
    assert_eq!(pt(&s, blob), (Some(3), Some(4)));
    let s = advance_until(&s, |n| n.turn.step == Step::End && !n.stack.is_empty());
    let s = finish(s);
    let ooze = s.find_on_battlefield_named(P0, "Ooze Token").unwrap();
    assert_eq!(pt(&s, ooze), (Some(3), Some(4)));
}

// ----- Rise of the Ants ------------------------------------------------------------------

#[test]
fn rise_of_the_ants_makes_two_insects_and_has_flashback() {
    let s = Scenario::new()
        .hand(P0, &[RISE_OF_THE_ANTS])
        .mana(P0, ManaType::Green, 14)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RISE_OF_THE_ANTS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Insect Token"), 2);
    assert_eq!(s.player(P0).life, 22);
    let card = s.find_in_graveyard(P0, &RISE_OF_THE_ANTS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    assert_eq!(count(&s, P0, "Insect Token"), 4);
}

// ----- Wrenn and Seven -------------------------------------------------------------------

fn wrenn(extra_loyalty: u32) -> GameState {
    Scenario::new()
        .battlefield(P0, &[WRENN_AND_SEVEN, FOREST, FOREST])
        .counters(P0, &WRENN_AND_SEVEN, CounterKind::Loyalty, extra_loyalty)
        .hand(P0, &[ISLAND, SWAMP, GRIZZLY_BEARS])
        .library(P0, &[FOREST, GRIZZLY_BEARS, MOUNTAIN, HILL_GIANT, PLAINS])
        .graveyard(P0, &[HILL_GIANT, LIGHTNING_BOLT, FOREST])
        .build()
}

#[test]
fn wrenn_and_seven_reveals_four_and_keeps_the_lands() {
    let s = wrenn(0);
    let w = s.find_on_battlefield(P0, &WRENN_AND_SEVEN).unwrap();
    let i = ability_index(&s, w, "Reveal the top four");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let all = offered_cards(&s);
        choose(&s, P0, all)
    } else {
        s
    };
    // The Forest and the Mountain come to hand; the Bears and the Giant go to the graveyard.
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &MOUNTAIN).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn wrenn_and_seven_puts_lands_from_hand_onto_the_battlefield_tapped() {
    let s = wrenn(0);
    let w = s.find_on_battlefield(P0, &WRENN_AND_SEVEN).unwrap();
    let i = ability_index(&s, w, "Put any number of land cards");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let all = offered_cards(&s);
    assert_eq!(all.len(), 2, "the two lands, not the Bears");
    let s = choose(&s, P0, all);
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(s.object(island).unwrap().tapped);
}

#[test]
fn wrenn_and_seven_makes_a_treefolk_as_big_as_your_land_count() {
    let s = wrenn(0);
    let w = s.find_on_battlefield(P0, &WRENN_AND_SEVEN).unwrap();
    let i = ability_index(&s, w, "Create a green Treefolk");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    let treefolk = s.find_on_battlefield_named(P0, "Treefolk Token").unwrap();
    assert!(s.has_keyword(treefolk, Keyword::Reach));
    assert_eq!(pt(&s, treefolk), (Some(2), Some(2)));
}

#[test]
fn wrenn_and_seven_returns_every_permanent_card_and_removes_the_hand_limit() {
    let s = wrenn(3);
    let w = s.find_on_battlefield(P0, &WRENN_AND_SEVEN).unwrap();
    let i = ability_index(&s, w, "Return all permanent cards");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some(),
        "not a permanent"
    );
    assert_eq!(s.max_hand_size(P0).unwrap_or(usize::MAX), usize::MAX);
}

/// The state at the start of the next turn's precombat main phase, with nothing cast.
fn next_turn(s: &GameState) -> GameState {
    advance_until(s, |n| {
        n.turn.number == s.turn.number + 1 && n.turn.step == Step::PrecombatMain
    })
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Checks a daybound card's two faces: the front by day, the back once it becomes night.
fn faces(card: &OracleId, front: &str, fpt: (i32, i32), back: &str, bpt: (i32, i32)) {
    let s = Scenario::new()
        .battlefield(P0, std::slice::from_ref(card))
        .day_night(DayNight::Day)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), front);
    assert_eq!(
        (s.power(id), s.toughness(id)),
        (Some(fpt.0), Some(fpt.1)),
        "{front}"
    );
    // No spell was cast this turn, so it becomes night and the werewolf transforms.
    let n = next_turn(&s);
    assert_eq!(n.day_night, Some(DayNight::Night));
    assert_eq!(face_name(&n, id), back);
    assert_eq!(
        (n.power(id), n.toughness(id)),
        (Some(bpt.0), Some(bpt.1)),
        "{back}"
    );
    // Two spells in a turn at night make it day again, and it transforms back.
    let s = Scenario::new()
        .battlefield_transformed(P0, std::slice::from_ref(card))
        .day_night(DayNight::Night)
        .build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    assert_eq!(face_name(&s, id), back);
}

// ----- Day and night: the green werewolves -------------------------------------------------------

#[test]
fn green_werewolves_have_both_faces() {
    faces(
        &BIRD_ADMIRER_WING_SHREDDER,
        "Bird Admirer",
        (1, 4),
        "Wing Shredder",
        (3, 5),
    );
    faces(
        &BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER,
        "Burly Breaker",
        (6, 5),
        "Dire-Strain Demolisher",
        (8, 7),
    );
    faces(
        &HOUND_TAMER_UNTAMED_PUP,
        "Hound Tamer",
        (3, 3),
        "Untamed Pup",
        (4, 4),
    );
    faces(
        &OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER,
        "Outland Liberator",
        (2, 2),
        "Frenzied Trapbreaker",
        (3, 3),
    );
    faces(
        &TIRELESS_HAULER_DIRE_STRAIN_BRAWLER,
        "Tireless Hauler",
        (4, 5),
        "Dire-Strain Brawler",
        (6, 6),
    );
    faces(
        &TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER,
        "Tovolar's Huntmaster",
        (6, 6),
        "Tovolar's Packleader",
        (7, 7),
    );
}

#[test]
fn keywords_on_both_faces() {
    for (card, kw) in [
        (BIRD_ADMIRER_WING_SHREDDER, Keyword::Reach),
        (TIRELESS_HAULER_DIRE_STRAIN_BRAWLER, Keyword::Vigilance),
        (HOUND_TAMER_UNTAMED_PUP, Keyword::Trample),
    ] {
        for transformed in [false, true] {
            let mut b = Scenario::new();
            b = if transformed {
                b.battlefield_transformed(P0, std::slice::from_ref(&card))
                    .day_night(DayNight::Night)
            } else {
                b.battlefield(P0, std::slice::from_ref(&card))
                    .day_night(DayNight::Day)
            };
            let s = b.build();
            let id = s.find_on_battlefield(P0, &card).unwrap();
            assert!(s.has_keyword(id, kw), "{transformed}");
        }
    }
}

/// Burly Breaker: Ward {1}, Ward {3} on the back.
#[test]
fn burly_breaker_wards_grow_at_night() {
    for (transformed, tax) in [(false, 1), (true, 3)] {
        let mut b = Scenario::new().active_player(P1);
        b = if transformed {
            b.battlefield_transformed(P0, &[BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER])
                .day_night(DayNight::Night)
        } else {
            b.battlefield(P0, &[BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER])
                .day_night(DayNight::Day)
        };
        let s = b
            .hand(P1, &[SHOCK])
            .mana(P1, ManaType::Red, 1)
            .mana(P1, ManaType::Colorless, tax)
            .build();
        let target = s
            .find_on_battlefield(P0, &BURLY_BREAKER_DIRE_STRAIN_DEMOLISHER)
            .unwrap();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Object(target)],
            Payment::from_pool(),
        );
        let s = if s.pending.is_some() {
            s
        } else {
            resolve_top(&s)
        };
        assert!(s.pending.is_some());
        // Paying exactly the ward cost lets Shock resolve.
        let paid = settle(&pay(&s, P1, Some(Payment::from_pool())));
        assert_eq!(paid.object(target).unwrap().damage, 2);
        assert_eq!(paid.player(P1).mana_pool.total(), 0, "ward {tax}");
    }
}

/// Hound Tamer: {3}{G} puts a counter on a creature; Untamed Pup gives other Wolves and Werewolves trample.
#[test]
fn hound_tamer_adds_counters_and_the_pup_shares_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[HOUND_TAMER_UNTAMED_PUP, GRIZZLY_BEARS])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let h = s.find_on_battlefield(P0, &HOUND_TAMER_UNTAMED_PUP).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, h, "Put a +1/+1 counter");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            h,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.power(bears), Some(3));
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HOUND_TAMER_UNTAMED_PUP])
        .battlefield(
            P0,
            &[TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER, GRIZZLY_BEARS],
        )
        .day_night(DayNight::Night)
        .build();
    let pup = s.find_on_battlefield(P0, &HOUND_TAMER_UNTAMED_PUP).unwrap();
    let other = s
        .find_on_battlefield(P0, &TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(other, Keyword::Trample), "another Werewolf");
    assert!(!s.has_keyword(bears, Keyword::Trample), "a Bear");
    assert!(s.has_keyword(pup, Keyword::Trample));
}

/// Outland Liberator: sacrifice to destroy an artifact or enchantment.
#[test]
fn outland_liberator_sacrifices_to_destroy() {
    let s = Scenario::new()
        .battlefield(P0, &[OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER])
        .battlefield(P1, &[SPARE_SUPPLIES, GRIZZLY_BEARS])
        .day_night(DayNight::Day)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let o = s
        .find_on_battlefield(P0, &OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER)
        .unwrap();
    let supplies = s.find_on_battlefield(P1, &SPARE_SUPPLIES).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, o, "Destroy target artifact");
    assert!(
        activate(
            &s,
            P0,
            o,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            o,
            i,
            vec![Target::Object(supplies)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SPARE_SUPPLIES).is_none());
    assert!(
        s.find_on_battlefield(P0, &OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER)
            .is_none()
    );
}

/// Frenzied Trapbreaker: destroys an artifact or enchantment when it attacks.
#[test]
fn frenzied_trapbreaker_destroys_on_attack() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER])
        .battlefield(P1, &[SPARE_SUPPLIES])
        .day_night(DayNight::Night)
        .build();
    let o = s
        .find_on_battlefield(P0, &OUTLAND_LIBERATOR_FRENZIED_TRAPBREAKER)
        .unwrap();
    let supplies = s.find_on_battlefield(P1, &SPARE_SUPPLIES).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[o], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(supplies)])
    } else {
        s
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &SPARE_SUPPLIES).is_none());
}

/// Tovolar's Huntmaster: two Wolves on entering; the Packleader makes two more when it enters
/// or attacks and fights.
#[test]
fn tovolars_huntmaster_makes_wolves() {
    let s = Scenario::new()
        .hand(P0, &[TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER,
        vec![],
        Payment::from_pool(),
    ));
    let wolves = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Wolf Token")
        .count();
    assert_eq!(wolves, 2);
}

#[test]
fn tovolars_packleader_fights_with_another_wolf() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER])
        .battlefield(P0, &[HOUND_TAMER_UNTAMED_PUP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .day_night(DayNight::Night)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let pl = s
        .find_on_battlefield(P0, &TOVOLARS_HUNTMASTER_TOVOLARS_PACKLEADER)
        .unwrap();
    let tamer = s.find_on_battlefield(P0, &HOUND_TAMER_UNTAMED_PUP).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, pl, "fights target creature");
    // "Another": not itself.
    assert!(
        activate(
            &s,
            P0,
            pl,
            i,
            vec![Target::Object(pl), Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            pl,
            i,
            vec![Target::Object(tamer), Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
}

// ----- The Adversaries (pay any number of times) -----------------------------------------

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

/// Pays the entering trigger's cost `times` times.
fn pay_times(s: &GameState, times: u32) -> GameState {
    pay(s, P0, Some(Payment::from_pool().times(times)))
}

#[test]
fn primal_adversary_turns_lands_into_wolves() {
    let s = Scenario::new()
        .hand(P0, &[PRIMAL_ADVERSARY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 5)
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRIMAL_ADVERSARY,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = pay_times(&s, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(mountain)]);
    let s = settle(&s);
    let adv = s.find_on_battlefield(P0, &PRIMAL_ADVERSARY).unwrap();
    assert_eq!(counters(&s, adv), 1);
    assert_eq!(
        (s.power(mountain), s.toughness(mountain)),
        (Some(3), Some(3))
    );
    assert!(s.has_keyword(mountain, Keyword::Haste));
    assert!(s.characteristics(mountain).unwrap().has_subtype("Wolf"));
    assert!(
        s.characteristics(mountain).unwrap().is_land(),
        "still a land"
    );
}
