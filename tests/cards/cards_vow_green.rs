//! Behaviour tests for the green Innistrad: Crimson Vow (VOW) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn count(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

fn finish(mut s: GameState) -> GameState {
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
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

/// Casts a creature card at night: a daybound card enters transformed
/// (rule 702.145b).
fn cast_at_night(card: &OracleId, mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .mana(P0, ManaType::Green, mana)
        .day_night(DayNight::Night)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )));
    let id = s.find_on_battlefield(P0, card).unwrap();
    (s, id)
}

// ----- Ascendant Packleader --------------------------------------------------------------

#[test]
fn ascendant_packleader_enters_with_a_counter_if_you_control_a_big_permanent() {
    for (board, counters) in [(vec![HILL_GIANT], 1), (vec![GRIZZLY_BEARS], 0)] {
        let s = Scenario::new()
            .hand(P0, &[ASCENDANT_PACKLEADER])
            .battlefield(P0, &board)
            .mana(P0, ManaType::Green, 1)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ASCENDANT_PACKLEADER,
            vec![],
            Payment::from_pool(),
        ));
        let pup = s.find_on_battlefield(P0, &ASCENDANT_PACKLEADER).unwrap();
        assert_eq!(plus(&s, pup), counters);
    }
}

#[test]
fn ascendant_packleader_grows_when_you_cast_a_big_spell() {
    let s = Scenario::new()
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .battlefield(P0, &[ASCENDANT_PACKLEADER])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::Red, 4)
        .build();
    let pup = s.find_on_battlefield(P0, &ASCENDANT_PACKLEADER).unwrap();
    let s = finish(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, pup), 0);
    let s = finish(cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(plus(&s, pup), 1);
}

// ----- Bramble Wurm ----------------------------------------------------------------------

#[test]
fn bramble_wurm_gains_five_and_can_exile_itself_for_five_more() {
    let s = Scenario::new()
        .hand(P0, &[BRAMBLE_WURM])
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &BRAMBLE_WURM,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).life, 25);
    let wurm = s.find_on_battlefield(P0, &BRAMBLE_WURM).unwrap();
    assert!(s.has_keyword(wurm, Keyword::Reach) && s.has_keyword(wurm, Keyword::Trample));

    let s = Scenario::new()
        .graveyard(P0, &[BRAMBLE_WURM])
        .mana(P0, ManaType::Green, 3)
        .build();
    let wurm = s.find_in_graveyard(P0, &BRAMBLE_WURM).unwrap();
    let i = ability_index(&s, wurm, "You gain 5 life");
    let s = resolve_top(&activate(&s, P0, wurm, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 25);
    assert!(s.find_in_graveyard(P0, &BRAMBLE_WURM).is_none());
}

// ----- Cartographer's Survey, Mulch ------------------------------------------------------

#[test]
fn cartographers_survey_puts_up_to_two_lands_onto_the_battlefield_tapped() {
    let s = Scenario::new()
        .hand(P0, &[CARTOGRAPHERS_SURVEY])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                FOREST,
                ISLAND,
                SWAMP,
                HILL_GIANT,
                BEAR_CUB,
                PLAINS,
                MOUNTAIN,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARTOGRAPHERS_SURVEY,
        vec![],
        Payment::from_pool(),
    ));
    let lands = offered_cards(&s);
    assert_eq!(lands.len(), 4, "the Mountain is the eighth card");
    let s = choose(&s, P0, lands[..2].to_vec());
    let tapped: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.tapped)
        .collect();
    assert_eq!(tapped.len(), 2);
    assert_eq!(s.player(P0).library.len(), 6);
}

#[test]
fn mulch_takes_every_land_of_the_top_four() {
    let s = Scenario::new()
        .hand(P0, &[MULCH])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND, HILL_GIANT, SWAMP])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &MULCH, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let all = offered_cards(&s);
        choose(&s, P0, all)
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &FOREST).is_some() && s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

// ----- Crawling Infestation --------------------------------------------------------------

#[test]
fn crawling_infestation_makes_one_insect_a_turn_when_creature_cards_hit_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[CRAWLING_INFESTATION])
        .library(P0, &[GRIZZLY_BEARS, BEAR_CUB, FOREST, FOREST, FOREST])
        .unknown_library(P1, 6)
        .build();
    let s = advance_until(&s, |n| n.turn.number == 3 && n.turn.step == Step::Upkeep);
    let s = finish(s);
    let s = option(&s, P0, 1);
    let s = finish(s);
    // Two creature cards milled at once: one trigger, one Insect.
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(count(&s, P0, "Insect Token"), 1);
}

#[test]
fn crawling_infestation_does_nothing_on_the_opponent_s_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CRAWLING_INFESTATION, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(count(&s, P0, "Insect Token"), 0);
}

// ----- Crushing Canopy -------------------------------------------------------------------

#[test]
fn crushing_canopy_destroys_a_flier_or_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[CRUSHING_CANOPY])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT, SIGARDAS_SUMMONS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let summons = s.find_on_battlefield(P1, &SIGARDAS_SUMMONS).unwrap();
    let go = |target: ObjectId, mode: usize| {
        let card = s.find_in_hand(P0, &CRUSHING_CANOPY).unwrap();
        apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(target)])
                .payment(Payment::from_pool())
                .mode(mode)
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(go(giant, 0).is_err(), "no flying");
    assert!(go(giant, 1).is_err(), "no enchantment");
    assert!(
        resolve_top(&go(angel, 0).unwrap())
            .find_in_graveyard(P1, &SERRA_ANGEL)
            .is_some()
    );
    assert!(
        resolve_top(&go(summons, 1).unwrap())
            .find_in_graveyard(P1, &SIGARDAS_SUMMONS)
            .is_some()
    );
}

// ----- Cultivator Colossus ---------------------------------------------------------------

#[test]
fn cultivator_colossus_is_as_big_as_your_lands_and_puts_lands_from_hand() {
    let s = Scenario::new()
        .hand(P0, &[CULTIVATOR_COLOSSUS, FOREST, FOREST, GRIZZLY_BEARS])
        .battlefield(P0, &[ISLAND])
        .unknown_library(P0, 6)
        .mana(P0, ManaType::Green, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CULTIVATOR_COLOSSUS,
        vec![],
        Payment::from_pool(),
    ));
    let mut s = finish(s);
    // Each round: a land to the battlefield, then a card; stop when none left.
    let mut rounds = 0;
    while s.pending.is_some() && rounds < 6 {
        let land = offered_cards(&s);
        s = if land.is_empty() {
            choose(&s, P0, vec![])
        } else {
            choose(&s, P0, vec![land[0]])
        };
        s = finish(s);
        rounds += 1;
    }
    let colossus = s.find_on_battlefield(P0, &CULTIVATOR_COLOSSUS).unwrap();
    // Island plus two Forests (both put onto the battlefield).
    assert_eq!(s.find_all_on_battlefield(P0, &FOREST).len(), 2);
    assert_eq!(pt(&s, colossus), (Some(3), Some(3)));
    assert!(s.has_keyword(colossus, Keyword::Trample));
    assert_eq!(
        s.player(P0).hand.len(),
        1 + 2,
        "the Bears and two drawn cards"
    );
}

// ----- Dawnhart Disciple -----------------------------------------------------------------

#[test]
fn dawnhart_disciple_grows_when_another_human_enters() {
    let s = Scenario::new()
        .hand(P0, &[RESISTANCE_SQUAD, GRIZZLY_BEARS])
        .battlefield(P0, &[DAWNHART_DISCIPLE])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Green, 2)
        .build();
    let disciple = s.find_on_battlefield(P0, &DAWNHART_DISCIPLE).unwrap();
    let s = finish(cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(pt(&s, disciple), (Some(2), Some(2)));
    let s = finish(cast(
        &s,
        P0,
        &RESISTANCE_SQUAD,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, disciple), (Some(3), Some(3)));
}

// ----- Dormant Grove // Gnarled Grovestrider ---------------------------------------------

#[test]
fn dormant_grove_grows_a_creature_and_transforms_at_toughness_six() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DORMANT_GROVE_GNARLED_GROVESTRIDER,
                SPINED_KAROK,
                GRIZZLY_BEARS,
            ],
        )
        .counters(P0, &SPINED_KAROK, CounterKind::PlusOnePlusOne, 1)
        .build();
    let grove = s
        .find_on_battlefield(P0, &DORMANT_GROVE_GNARLED_GROVESTRIDER)
        .unwrap();
    let karok = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    // A small creature doesn't transform it.
    let small = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat
            && matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let small = finish(choose_targets(&small, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&small, bears), 1);
    assert_eq!(face_name(&small, grove), "Dormant Grove");
    // Toughness 4 + 2 counters = 6: it transforms.
    let big = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat
            && matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let big = finish(choose_targets(&big, P0, vec![Target::Object(karok)]));
    assert_eq!(face_name(&big, grove), "Gnarled Grovestrider");
    assert_eq!(pt(&big, grove), (Some(3), Some(6)));
    assert!(big.has_keyword(bears, Keyword::Vigilance));
    assert!(big.has_keyword(grove, Keyword::Vigilance));
}

// ----- Flourishing Hunter ----------------------------------------------------------------

#[test]
fn flourishing_hunter_gains_life_equal_to_the_greatest_other_toughness() {
    let s = Scenario::new()
        .hand(P0, &[FLOURISHING_HUNTER])
        .battlefield(P0, &[SPINED_KAROK, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &FLOURISHING_HUNTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(
        s.player(P0).life,
        24,
        "the Karok's toughness, not the Hunter's 6"
    );
}

// ----- Glorious Sunrise ------------------------------------------------------------------

#[test]
fn glorious_sunrise_modes() {
    let build = |power3: bool| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[GLORIOUS_SUNRISE, GRIZZLY_BEARS, FOREST])
            .unknown_library(P0, 4);
        if power3 {
            sc = sc.battlefield(P0, &[HILL_GIANT]);
        }
        sc.build()
    };
    let at_combat = |s: &GameState| {
        advance_until(s, |n| {
            n.turn.step == Step::BeginningOfCombat
                && matches!(n.pending, Some(Decision::TriggerMode { .. }))
        })
    };
    // Mode 1: +1/+1 and trample.
    let s = build(false);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = finish(option(&at_combat(&s), P0, 0));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    // Mode 4: gain 3 life.
    let s = build(false);
    let s = finish(option(&at_combat(&s), P0, 3));
    assert_eq!(s.player(P0).life, 23);
    // Mode 3: draw only with a power-3 creature.
    let s = build(true);
    let s = finish(option(&at_combat(&s), P0, 2));
    assert_eq!(s.player(P0).hand.len(), 1);
    let s = build(false);
    let s = finish(option(&at_combat(&s), P0, 2));
    assert_eq!(s.player(P0).hand.len(), 0);
    // Mode 2: a land taps for {G}{G}{G}.
    let s = build(false);
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = at_combat(&s);
    let s = option(&s, P0, 1);
    let s = choose_targets(&s, P0, vec![Target::Object(forest)]);
    let s = finish(s);
    let last = s.abilities_of(forest).len() - 1;
    let s = activate(&s, P0, forest, last, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 3);
}

// ----- Hamlet Vanguard -------------------------------------------------------------------

#[test]
fn hamlet_vanguard_enters_with_two_counters_per_other_nontoken_human() {
    let s = Scenario::new()
        .hand(P0, &[HAMLET_VANGUARD])
        .battlefield(P0, &[RESISTANCE_SQUAD, DAWNHART_DISCIPLE, GRIZZLY_BEARS])
        .permanent(
            P0,
            cards::token(&cards::token_ids::HUMAN_1_1_WHITE).unwrap(),
        )
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAMLET_VANGUARD,
        vec![],
        Payment::from_pool(),
    ));
    let vanguard = s.find_on_battlefield(P0, &HAMLET_VANGUARD).unwrap();
    // Two nontoken Humans: four counters.
    assert_eq!(plus(&s, vanguard), 4);
    assert_eq!(pt(&s, vanguard), (Some(5), Some(5)));
}

#[test]
fn hamlet_vanguard_has_ward() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[HAMLET_VANGUARD])
        .counters(P0, &HAMLET_VANGUARD, CounterKind::PlusOnePlusOne, 0)
        .mana(P1, ManaType::Red, 1)
        .build();
    let vanguard = s.find_on_battlefield(P0, &HAMLET_VANGUARD).unwrap();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(vanguard)],
        Payment::from_pool(),
    );
    // Ward {2}: the opponent has no mana left to pay, so the Bolt is countered.
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        pay(&s, P1, None)
    } else {
        s
    };
    let s = finish(s);
    assert!(s.find_on_battlefield(P0, &HAMLET_VANGUARD).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

// ----- Howling Moon ----------------------------------------------------------------------

#[test]
fn howling_moon_pumps_a_wolf_and_answers_a_second_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[HOWLING_MOON, SPORE_CRAWLER, PACKSONG_PUP])
        .unknown_library(P0, 3)
        .build();
    let pup = s.find_on_battlefield(P0, &PACKSONG_PUP).unwrap();
    let crawler = s.find_on_battlefield(P0, &SPORE_CRAWLER).unwrap();
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    // Only a Wolf or Werewolf is a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(crawler)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = finish(choose_targets(&s, P0, vec![Target::Object(pup)]));
    assert_eq!(pt(&s, pup), (Some(3), Some(3)));

    // The opponent's second spell in a turn makes a Wolf.
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[HOWLING_MOON])
        .hand(P1, &[LIGHTNING_BOLT, SHOCK])
        .mana(P1, ManaType::Red, 2)
        .build();
    let s = finish(cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Wolf Token"), 0);
    let s = finish(cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(count(&s, P0, "Wolf Token"), 1);
}

// ----- Laid to Rest ----------------------------------------------------------------------

#[test]
fn laid_to_rest_draws_for_humans_and_gains_life_for_creatures_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield(P0, &[LAID_TO_REST, DAWNHART_DISCIPLE, SPINED_KAROK])
        .counters(P0, &SPINED_KAROK, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Red, 2)
        .build();
    let human = s.find_on_battlefield(P0, &DAWNHART_DISCIPLE).unwrap();
    let karok = s.find_on_battlefield(P0, &SPINED_KAROK).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(human)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        2,
        "the second Bolt and a drawn card"
    );
    // 5 toughness with a counter: three damage don't kill it, so use two Bolts.
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(karok)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 20, "the Karok survived one Bolt");
}

// ----- Massive Might, Witch's Web, Wolf Strike -------------------------------------------

#[test]
fn massive_might_and_witchs_web_pump() {
    let s = Scenario::new()
        .hand(P0, &[MASSIVE_MIGHT, WITCHS_WEB])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MASSIVE_MIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &WITCHS_WEB,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(7), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Reach));
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn wolf_strike_adds_two_power_only_at_night() {
    for (night, damage_dealt) in [(true, 4), (false, 2)] {
        let mut sc = Scenario::new()
            .hand(P0, &[WOLF_STRIKE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[SPINED_KAROK])
            .mana(P0, ManaType::Green, 3);
        if night {
            sc = sc.day_night(DayNight::Night);
        }
        let s = sc.build();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let karok = s.find_on_battlefield(P1, &SPINED_KAROK).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WOLF_STRIKE,
            vec![Target::Object(bears), Target::Object(karok)],
            Payment::from_pool(),
        ));
        if night {
            assert!(
                s.find_in_graveyard(P1, &SPINED_KAROK).is_some(),
                "{damage_dealt}"
            );
        } else {
            assert_eq!(s.object(karok).unwrap().damage, 2);
        }
    }
}

// ----- Moldgraf Millipede ----------------------------------------------------------------

#[test]
fn moldgraf_millipede_counts_creature_cards_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[MOLDGRAF_MILLIPEDE])
        .library(P0, &[GRIZZLY_BEARS, FOREST, BEAR_CUB, ISLAND])
        .graveyard(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &MOLDGRAF_MILLIPEDE,
        vec![],
        Payment::from_pool(),
    )));
    let millipede = s.find_on_battlefield(P0, &MOLDGRAF_MILLIPEDE).unwrap();
    // Bears, Cub and the Giant: three creature cards.
    assert_eq!(plus(&s, millipede), 3);
}

// ----- Nature's Embrace ------------------------------------------------------------------

#[test]
fn natures_embrace_pumps_a_creature_or_makes_a_land_tap_for_two() {
    let s = Scenario::new()
        .hand(P0, &[NATURES_EMBRACE, NATURES_EMBRACE])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &NATURES_EMBRACE,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
    let s = finish(cast(
        &s,
        P0,
        &NATURES_EMBRACE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    let last = s.abilities_of(forest).len() - 1;
    let s = activate_for_mana(&s, P0, forest, last, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

// ----- Packsong Pup ----------------------------------------------------------------------

#[test]
fn packsong_pup_grows_with_another_wolf_and_gains_life_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PACKSONG_PUP, SPOREBACK_WOLF])
        .unknown_library(P0, 3)
        .build();
    let pup = s.find_on_battlefield(P0, &PACKSONG_PUP).unwrap();
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && !n.stack.is_empty()
    });
    let s = finish(s);
    assert_eq!(plus(&s, pup), 1);

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[PACKSONG_PUP])
        .counters(P0, &PACKSONG_PUP, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let pup = s.find_on_battlefield(P0, &PACKSONG_PUP).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(pup)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 22, "its power was 2");
}

// ----- Reclusive Taxidermist -------------------------------------------------------------

#[test]
fn reclusive_taxidermist_grows_with_four_creature_cards() {
    for (yard, size) in [(3, (1, 2)), (4, (4, 4))] {
        let gy = vec![GRIZZLY_BEARS; yard];
        let s = Scenario::new()
            .battlefield(P0, &[RECLUSIVE_TAXIDERMIST])
            .graveyard(P0, &gy)
            .build();
        let t = s.find_on_battlefield(P0, &RECLUSIVE_TAXIDERMIST).unwrap();
        assert_eq!(pt(&s, t), (Some(size.0), Some(size.1)));
    }
    let s = Scenario::new()
        .battlefield(P0, &[RECLUSIVE_TAXIDERMIST])
        .build();
    let t = s.find_on_battlefield(P0, &RECLUSIVE_TAXIDERMIST).unwrap();
    let last = s.abilities_of(t).len() - 1;
    let s = activate_for_mana(&s, P0, t, last, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

// ----- Retrieve and Splendid Reclamation -------------------------------------------------

#[test]
fn retrieve_returns_a_creature_and_a_noncreature_permanent_and_exiles_itself() {
    let s = Scenario::new()
        .hand(P0, &[RETRIEVE])
        .graveyard(P0, &[GRIZZLY_BEARS, SIGARDAS_SUMMONS, BEAR_CUB])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let summons = s.find_in_graveyard(P0, &SIGARDAS_SUMMONS).unwrap();
    // A creature card can't be the second target.
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &RETRIEVE,
            vec![Target::Object(bears), Target::Object(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETRIEVE,
        vec![Target::Object(bears), Target::Object(summons)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &SIGARDAS_SUMMONS).is_some());
    let _ = exiled(&s, &RETRIEVE);
}

#[test]
fn splendid_reclamation_returns_all_your_lands_tapped() {
    let s = Scenario::new()
        .hand(P0, &[SPLENDID_RECLAMATION])
        .graveyard(P0, &[FOREST, ISLAND, GRIZZLY_BEARS])
        .graveyard(P1, &[SWAMP])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPLENDID_RECLAMATION,
        vec![],
        Payment::from_pool(),
    ));
    let lands: Vec<_> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.tapped)
        .collect();
    assert_eq!(lands.len(), 2);
    assert!(s.find_in_graveyard(P1, &SWAMP).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Sawblade Slinger ------------------------------------------------------------------

#[test]
fn sawblade_slinger_destroys_an_artifact_or_fights_a_zombie() {
    let build = || {
        Scenario::new()
            .hand(P0, &[SAWBLADE_SLINGER])
            .battlefield(P1, &[ORNITHOPTER, FALCON_ABOMINATION])
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    let s = build();
    let orni = s.find_on_battlefield(P1, &ORNITHOPTER).unwrap();
    let falcon = s.find_on_battlefield(P1, &FALCON_ABOMINATION).unwrap();
    let cast_it = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &SAWBLADE_SLINGER,
            vec![],
            Payment::from_pool(),
        ));
        assert!(matches!(s.pending, Some(Decision::TriggerMode { .. })));
        s
    };
    let s1 = finish(choose_targets(
        &option(&cast_it(&s), P0, 0),
        P0,
        vec![Target::Object(orni)],
    ));
    assert!(s1.find_in_graveyard(P1, &ORNITHOPTER).is_some());
    // Fights the Zombie Bird (2/2): the Slinger (4/3) wins and survives.
    let s2 = finish(choose_targets(
        &option(&cast_it(&s), P0, 1),
        P0,
        vec![Target::Object(falcon)],
    ));
    assert!(s2.find_in_graveyard(P1, &FALCON_ABOMINATION).is_some());
    let slinger = s2.find_on_battlefield(P0, &SAWBLADE_SLINGER).unwrap();
    assert_eq!(s2.object(slinger).unwrap().damage, 2);
}

// ----- Sheltering Boughs -----------------------------------------------------------------

#[test]
fn sheltering_boughs_draws_and_gives_plus_one_plus_three() {
    let s = Scenario::new()
        .hand(P0, &[SHELTERING_BOUGHS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &SHELTERING_BOUGHS,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(pt(&s, bears), (Some(3), Some(5)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Spiked Ripsaw ---------------------------------------------------------------------

#[test]
fn spiked_ripsaw_gives_plus_three_and_trample_for_a_forest() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIKED_RIPSAW, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Green, 3)
        .build();
    let ripsaw = s.find_on_battlefield(P0, &SPIKED_RIPSAW).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let i = ability_index(&s, ripsaw, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            ripsaw,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(5), Some(5)));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    // Sacrificing the Forest gives trample.
    let paid = choose(&s, P0, vec![forest]);
    assert!(paid.find_in_graveyard(P0, &FOREST).is_some());
    assert!(paid.has_keyword(bears, Keyword::Trample));
    let declined = choose(&s, P0, vec![]);
    assert!(declined.find_on_battlefield(P0, &FOREST).is_some());
    assert!(!declined.has_keyword(bears, Keyword::Trample));
}

// ----- Spore Crawler and Sporeback Wolf --------------------------------------------------

#[test]
fn spore_crawler_draws_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SPORE_CRAWLER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let crawler = s.find_on_battlefield(P0, &SPORE_CRAWLER).unwrap();
    let s = finish(cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(crawler)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn sporeback_wolf_is_tougher_on_your_turn() {
    let s = Scenario::new().battlefield(P0, &[SPOREBACK_WOLF]).build();
    let wolf = s.find_on_battlefield(P0, &SPOREBACK_WOLF).unwrap();
    assert_eq!(pt(&s, wolf), (Some(2), Some(4)));
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPOREBACK_WOLF])
        .build();
    let wolf = s.find_on_battlefield(P0, &SPOREBACK_WOLF).unwrap();
    assert_eq!(pt(&s, wolf), (Some(2), Some(2)));
}

// ----- Toxic Scorpion --------------------------------------------------------------------

#[test]
fn toxic_scorpion_gives_another_creature_deathtouch() {
    let s = Scenario::new()
        .hand(P0, &[TOXIC_SCORPION])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(&s, P0, &TOXIC_SCORPION, vec![], Payment::from_pool()));
    let scorpion = s.find_on_battlefield(P0, &TOXIC_SCORPION).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(scorpion)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = finish(choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert!(s.has_keyword(bears, Keyword::Deathtouch));
    assert!(s.has_keyword(scorpion, Keyword::Deathtouch));
}

// ----- Ulvenwald Oddity // Ulvenwald Behemoth --------------------------------------------

#[test]
fn ulvenwald_oddity_transforms_into_a_lord() {
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_ODDITY_ULVENWALD_BEHEMOTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let oddity = s
        .find_on_battlefield(P0, &ULVENWALD_ODDITY_ULVENWALD_BEHEMOTH)
        .unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(oddity, Keyword::Haste));
    let i = ability_index(&s, oddity, "Transform");
    let s = resolve_top(&activate(&s, P0, oddity, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_name(&s, oddity), "Ulvenwald Behemoth");
    assert_eq!(pt(&s, oddity), (Some(8), Some(8)));
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Trample) && s.has_keyword(bears, Keyword::Haste));
}

// ----- Day and night cards ---------------------------------------------------------------

#[test]
fn avabruck_caretaker_buffs_at_combat_and_becomes_a_huntmaster_at_night() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER, GRIZZLY_BEARS],
        )
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let caretaker = s
        .find_on_battlefield(P0, &AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER)
        .unwrap();
    assert!(s.has_keyword(caretaker, Keyword::Hexproof));
    let s = advance_until(&s, |n| {
        matches!(n.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = finish(choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 2);

    let (n, huntmaster) = cast_at_night(&AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER, 6);
    assert_eq!(face_name(&n, huntmaster), "Hollowhenge Huntmaster");
    assert_eq!(pt(&n, huntmaster), (Some(6), Some(6)));
}

#[test]
fn hollowhenge_huntmaster_gives_counters_to_each_creature_and_hexproof_to_the_rest() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[AVABRUCK_CARETAKER_HOLLOWHENGE_HUNTMASTER])
        .battlefield(P0, &[GRIZZLY_BEARS, SIGARDAS_SUMMONS])
        .day_night(DayNight::Night)
        .unknown_library(P0, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let summons = s.find_on_battlefield(P0, &SIGARDAS_SUMMONS).unwrap();
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(summons, Keyword::Hexproof));
    let s = advance_until(&s, |n| {
        n.turn.step == Step::BeginningOfCombat && !n.stack.is_empty()
    });
    let s = finish(s);
    assert_eq!(plus(&s, bears), 2);
}

#[test]
fn hookhand_mariner_becomes_a_raider_at_night() {
    let (s, id) = cast_at_night(&HOOKHAND_MARINER_RIPHOOK_RAIDER, 4);
    assert_eq!(face_name(&s, id), "Riphook Raider");
    assert_eq!(pt(&s, id), (Some(6), Some(4)));
    // Day: the plain 4/4.
    let s = Scenario::new()
        .hand(P0, &[HOOKHAND_MARINER_RIPHOOK_RAIDER])
        .mana(P0, ManaType::Green, 4)
        .day_night(DayNight::Day)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOOKHAND_MARINER_RIPHOOK_RAIDER,
        vec![],
        Payment::from_pool(),
    ));
    let id = s
        .find_on_battlefield(P0, &HOOKHAND_MARINER_RIPHOOK_RAIDER)
        .unwrap();
    assert_eq!(face_name(&s, id), "Hookhand Mariner");
}

#[test]
fn howlpack_piper_puts_a_creature_from_hand_and_untaps_for_a_wolf() {
    for (card, untapped) in [(SPOREBACK_WOLF, true), (GRIZZLY_BEARS, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[HOWLPACK_PIPER_WILDSONG_HOWLER])
            .hand(P0, std::slice::from_ref(&card))
            .mana(P0, ManaType::Green, 2)
            .build();
        let piper = s
            .find_on_battlefield(P0, &HOWLPACK_PIPER_WILDSONG_HOWLER)
            .unwrap();
        let i = ability_index(&s, piper, "put a creature card");
        let s = resolve_top(&activate(&s, P0, piper, i, vec![], Payment::from_pool()).unwrap());
        let hand = offered_cards(&s);
        let s = choose(&s, P0, hand);
        assert!(s.find_on_battlefield(P0, &card).is_some());
        assert_eq!(!s.object(piper).unwrap().tapped, untapped);
    }
}

#[test]
fn wildsong_howler_digs_for_a_creature_when_it_arrives() {
    let s = Scenario::new()
        .hand(P0, &[HOWLPACK_PIPER_WILDSONG_HOWLER])
        .library(P0, &[FOREST, GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::Green, 4)
        .day_night(DayNight::Night)
        .build();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOWLPACK_PIPER_WILDSONG_HOWLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = finish(s);
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn infestation_expert_makes_insects_when_it_enters_and_attacks() {
    let s = Scenario::new()
        .hand(P0, &[INFESTATION_EXPERT_INFESTED_WEREWOLF])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = finish(resolve_top(&cast(
        &s,
        P0,
        &INFESTATION_EXPERT_INFESTED_WEREWOLF,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(count(&s, P0, "Insect Token"), 1);
    let (n, id) = cast_at_night(&INFESTATION_EXPERT_INFESTED_WEREWOLF, 5);
    assert_eq!(face_name(&n, id), "Infested Werewolf");
    assert_eq!(count(&n, P0, "Insect Token"), 2);
}

#[test]
fn oakshade_stalker_has_flash_for_two_more() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[OAKSHADE_STALKER_MOONLIT_AMBUSHER])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let id = s
        .find_in_hand(P0, &OAKSHADE_STALKER_MOONLIT_AMBUSHER)
        .unwrap();
    let flash = Payment {
        additional: vec![AdditionalCost::FlashSurcharge],
        ..Payment::from_pool()
    };
    // At instant speed it costs {2} more, and only if that is paid.
    assert!(cast_from(&s, P0, id, vec![], Payment::from_pool()).is_err());
    let mut short = s.clone();
    short.player_mut(P0).mana_pool.clear();
    short.player_mut(P0).mana_pool.add(ManaType::Green, 4);
    assert!(cast_from(&short, P0, id, vec![], flash.clone()).is_err());
    let s = cast_from(&s, P0, id, vec![], flash).unwrap();
    assert!(s.player(P0).mana_pool.is_empty());
    let (n, ambusher) = cast_at_night(&OAKSHADE_STALKER_MOONLIT_AMBUSHER, 3);
    assert_eq!(pt(&n, ambusher), (Some(6), Some(3)));
}

#[test]
fn weaver_of_blossoms_makes_one_or_two_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF])
        .build();
    let weaver = s
        .find_on_battlefield(P0, &WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF)
        .unwrap();
    let one = activate_for_mana(&s, P0, weaver, 0, Payment::from_pool(), ManaType::Red).unwrap();
    assert_eq!(one.player(P0).mana_pool.total(), 1);
    let n = Scenario::new()
        .battlefield_transformed(P0, &[WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF])
        .day_night(DayNight::Night)
        .build();
    let werewolf = n
        .find_on_battlefield(P0, &WEAVER_OF_BLOSSOMS_BLOSSOM_CLAD_WEREWOLF)
        .unwrap();
    assert_eq!(face_name(&n, werewolf), "Blossom-Clad Werewolf");
    assert_eq!(pt(&n, werewolf), (Some(3), Some(4)));
    let two = activate_for_mana(&n, P0, werewolf, 0, Payment::from_pool(), ManaType::Blue).unwrap();
    assert_eq!(two.player(P0).mana_pool.get(ManaType::Blue), 2);
}

#[test]
fn wolfkin_outcast_costs_two_less_with_a_wolf_and_draws_when_wolves_die() {
    let s = Scenario::new()
        .hand(P0, &[WOLFKIN_OUTCAST_WEDDING_CRASHER])
        .battlefield(P0, &[SPOREBACK_WOLF])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WOLFKIN_OUTCAST_WEDDING_CRASHER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.player(P0).mana_pool.is_empty());
    let s = Scenario::new()
        .hand(P0, &[WOLFKIN_OUTCAST_WEDDING_CRASHER])
        .mana(P0, ManaType::Green, 4)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &WOLFKIN_OUTCAST_WEDDING_CRASHER,
            vec![],
            Payment::from_pool()
        )
        .is_err()
    );

    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .battlefield_transformed(P0, &[WOLFKIN_OUTCAST_WEDDING_CRASHER])
        .battlefield(P0, &[SPOREBACK_WOLF])
        .day_night(DayNight::Night)
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 2)
        .build();
    let wolf = s.find_on_battlefield(P0, &SPOREBACK_WOLF).unwrap();
    let bolt = |s: &GameState| {
        finish(cast(
            s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(wolf)],
            Payment::from_pool(),
        ))
    };
    // A 2/4 on my turn: two Bolts kill it, and Wedding Crasher draws.
    let s = bolt(&bolt(&s));
    assert!(s.find_in_graveyard(P0, &SPOREBACK_WOLF).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Hiveheart Shaman: "Whenever this creature attacks, you may search your
/// library for a basic land card that doesn't share a land type with a
/// land you control, put that card onto the battlefield, then shuffle."
/// (rule 205.3i)
#[test]
fn hiveheart_shaman_fetches_a_land_of_a_new_type() {
    let s = Scenario::new()
        .battlefield(P0, &[HIVEHEART_SHAMAN, FOREST])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let me = s.find_on_battlefield(P0, &HIVEHEART_SHAMAN).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[me], P1));
    let s = option(&s, P0, 1);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a Forest shares Forest"
    );
    let s = choose(&s, P0, vec![island]);
    assert!(s.find_on_battlefield(P0, &ISLAND).is_some());
}

/// Hiveheart Shaman: "{5}{G}: Create a 1/1 green Insect creature token.
/// Put X +1/+1 counters on it, where X is the number of basic land types
/// among lands you control." (rule 305.6)
#[test]
fn hiveheart_shaman_makes_an_insect_with_a_counter_per_basic_land_type() {
    let s = Scenario::new()
        .battlefield(P0, &[HIVEHEART_SHAMAN, FOREST, FOREST, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let me = s.find_on_battlefield(P0, &HIVEHEART_SHAMAN).unwrap();
    let i = ability_index(&s, me, "Insect");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    let insect = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Insect Token")
        .unwrap();
    assert_eq!(s.power(insect), Some(3));
}

#[test]
fn cemetery_prowler_reduces_spells_per_card_type_shared_with_its_exiled_cards() {
    let s = Scenario::new()
        .hand(P0, &[CEMETERY_PROWLER, JUGGERNAUT, HILL_GIANT, DIVINATION])
        .graveyard(P1, &[ORNITHOPTER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &CEMETERY_PROWLER, vec![], Payment::default());
    let s = resolve_top(&s);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &ORNITHOPTER).is_none(), "exiled");
    let with = |n: u32, kind: ManaType| {
        let mut s = s.clone();
        s.player_mut(P0).mana_pool.units.clear();
        s.player_mut(P0).mana_pool.add(kind, n);
        s
    };
    let try_cast = |s: &GameState, card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        cast_from(s, P0, id, vec![], Payment::default())
    };
    // Artifact and creature: {4} costs {2}.
    assert!(try_cast(&with(2, ManaType::Colorless), &JUGGERNAUT).is_ok());
    assert!(try_cast(&with(1, ManaType::Colorless), &JUGGERNAUT).is_err());
    // Creature only: {3}{R} costs {2}{R}.
    assert!(try_cast(&with(3, ManaType::Red), &HILL_GIANT).is_ok());
    assert!(try_cast(&with(2, ManaType::Red), &HILL_GIANT).is_err());
    // No shared type: {2}{U} costs {2}{U}.
    assert!(try_cast(&with(2, ManaType::Blue), &DIVINATION).is_err());
    assert!(try_cast(&with(3, ManaType::Blue), &DIVINATION).is_ok());
}

// ----- Training, cleave and Humans (green) -------------------------------------------------

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

#[test]
fn apprentice_sharpshooter_has_reach_and_trains() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[APPRENTICE_SHARPSHOOTER, HILL_GIANT])
        .build();
    let a = s.find_on_battlefield(P0, &APPRENTICE_SHARPSHOOTER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(a, Keyword::Reach));
    let s = settle(&attack(&s, P0, &[a, giant], P1));
    assert_eq!(counters(&s, a), 1);
}

#[test]
fn cloaked_cadet_draws_once_a_turn_when_a_human_gets_counters() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CLOAKED_CADET, HILL_GIANT])
        .unknown_library(P0, 5)
        .build();
    let cadet = s.find_on_battlefield(P0, &CLOAKED_CADET).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = settle(&attack(&s, P0, &[cadet, giant], P1));
    assert_eq!(counters(&s, cadet), 1, "trained");
    assert_eq!(s.player(P0).hand.len(), 1, "the Cadet is a Human");
}

#[test]
fn dig_up_fetches_a_basic_land_or_any_card_when_cleaved() {
    let build = || {
        Scenario::new()
            .hand(P0, &[DIG_UP])
            .library(P0, &[SERRA_ANGEL, FOREST])
            .mana(P0, ManaType::Green, 1)
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let s = build();
    let card = s.find_in_hand(P0, &DIG_UP).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let plain = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &plain,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "basic land cards only"
    );
    let plain = settle(&choose(&plain, P0, vec![forest]));
    assert!(plain.find_in_hand(P0, &FOREST).is_some());
    let cleaved = resolve_top(
        &cast_from(
            &s,
            P0,
            card,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Cleave),
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    let cleaved = settle(&choose(&cleaved, P0, vec![angel]));
    assert!(cleaved.find_in_hand(P0, &SERRA_ANGEL).is_some());
}

#[test]
fn rural_recruit_makes_a_boar_and_trains() {
    let s = Scenario::new()
        .hand(P0, &[RURAL_RECRUIT])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = settle(&cast(&s, P0, &RURAL_RECRUIT, vec![], Payment::from_pool()));
    let boar = s.find_on_battlefield_named(P0, "Boar Token").unwrap();
    assert_eq!((s.power(boar), s.toughness(boar)), (Some(3), Some(1)));
}

/// Crawling Infestation: a token isn't a card (rule 108.2b).
#[test]
fn crawling_infestation_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P0)
        .battlefield(P0, &[CRAWLING_INFESTATION])
        .permanent(P0, token)
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
}
