//! Behaviour tests for the cards of Global Series: Jiang Yanggu & Mu Yanling: each test puts the card in a
//! position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// How many permanents with this name `player` controls.
fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.battlefield
        .iter()
        .filter(|id| s.object(**id).unwrap().controller == player)
        .filter(|id| face_name(s, **id) == name)
        .count()
}

fn on(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| o.is_on_battlefield())
}

#[test]
fn mu_yanlings_three_loyalty_abilities() {
    let base = || {
        Scenario::new()
            .battlefield(P0, &[MU_YANLING, GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
            .unknown_library(P0, 9)
            .unknown_library(P1, 9)
    };
    let s = base().build();
    let (bears, giant) = (bf(&s, P0, &GRIZZLY_BEARS), bf(&s, P1, &HILL_GIANT));
    let s = resolve_top(&use_ability(&s, P0, &MU_YANLING, "+2", obj(bears)).unwrap());
    let s = attack(&to_declare_attackers(&s), P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::PostcombatMain
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        s.pending.is_none() || try_declare_blocks(&s, P1, &[(giant, bears)]).is_err(),
        "it can't be blocked"
    );

    let s = base().build();
    let s = resolve_top(&use_ability(&s, P0, &MU_YANLING, "−3", vec![]).unwrap());
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(use_ability(&base().build(), P0, &MU_YANLING, "−10", vec![]).is_err());

    let s = base()
        .counters(P0, &MU_YANLING, CounterKind::Loyalty, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &MU_YANLING, "−10", vec![]).unwrap());
    for card in [HILL_GIANT, SERRA_ANGEL] {
        assert!(s.object(bf(&s, P1, &card)).unwrap().tapped);
    }
    assert!(!s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().tapped);
    let turn = s.turn.number;
    let s = advance_until(&s, |s| s.turn.number > turn);
    assert_eq!(s.turn.active_player, P0);
}

#[test]
fn vivid_flying_fish_flies_only_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VIVID_FLYING_FISH])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (fish, giant) = (bf(&s, P0, &VIVID_FLYING_FISH), bf(&s, P1, &HILL_GIANT));
    assert!(!s.has_keyword(fish, Keyword::Flying));
    let s = attack(&s, P0, &[fish], P1);
    assert!(s.has_keyword(fish, Keyword::Flying));
    let s = advance_until(&s, |s| {
        s.pending.is_some() || s.turn.step == Step::PostcombatMain
    });
    assert!(s.pending.is_none() || try_declare_blocks(&s, P1, &[(giant, fish)]).is_err());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert!(!s.has_keyword(fish, Keyword::Flying));
}

#[test]
fn heavenly_qilin_lifts_another_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HEAVENLY_QILIN, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let (qilin, bears) = (bf(&s, P0, &HEAVENLY_QILIN), bf(&s, P0, &GRIZZLY_BEARS));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = attack(&s, P0, &[qilin], P1);
    let Some(Decision::TriggerTargets { .. }) = &s.pending else {
        panic!("expected a target, got {:?}", s.pending);
    };
    for refused in [qilin, giant] {
        let pick = GameAction::ChooseTargets {
            player: P0,
            targets: obj(refused),
        };
        assert!(apply(&s, pick, &ApplyFlags::NONE).is_err());
    }
    let s = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

#[test]
fn earth_origin_yak_pumps_your_creatures_itself_included() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EARTH_ORIGIN_YAK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let s = resolve_stack(&play(&s, P0, &EARTH_ORIGIN_YAK, vec![]));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (3, 3));
    assert_eq!(pt(&s, bf(&s, P0, &EARTH_ORIGIN_YAK)), (3, 5));
    assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
}

#[test]
fn small_instants_do_what_they_say() {
    let s = plenty(Scenario::new(), P0)
        .hand(
            P0,
            &[
                QILINS_BLESSING,
                DROWN_IN_SHAPELESSNESS,
                BREATH_OF_FIRE,
                CONFIDENCE_FROM_STRENGTH,
            ],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[HILL_GIANT, WALKING_CORPSE])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = play(&s, P0, &QILINS_BLESSING, obj(bears));
    assert_eq!(pt(&s, bears), (4, 4));
    let s = play(&s, P0, &CONFIDENCE_FROM_STRENGTH, obj(bears));
    assert_eq!(pt(&s, bears), (8, 8));
    assert!(s.has_keyword(bears, Keyword::Trample));
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &DROWN_IN_SHAPELESSNESS, obj(giant));
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_some());
    let corpse = bf(&s, P1, &WALKING_CORPSE);
    let s = play(&s, P0, &BREATH_OF_FIRE, obj(corpse));
    assert!(s.find_in_graveyard(P1, &WALKING_CORPSE).is_some());
}

/// Up to two creatures bounce; Mu Yanling comes from the graveyard without a
/// shuffle, or from the library with one.
#[test]
fn rhythmic_water_vortex_bounces_and_finds_mu_yanling() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[RHYTHMIC_WATER_VORTEX])
        .battlefield(P1, &[HILL_GIANT, WALKING_CORPSE])
        .graveyard(P0, &[MU_YANLING])
        .library(P0, &[FOREST, MU_YANLING, FOREST])
        .build();
    let (giant, corpse) = (bf(&s, P1, &HILL_GIANT), bf(&s, P1, &WALKING_CORPSE));
    let both = vec![Target::Object(giant), Target::Object(corpse)];
    let s = play(&s, P0, &RHYTHMIC_WATER_VORTEX, both);
    assert_eq!(s.player(P1).hand.len(), 2);
    for (zones, from_library) in [(0, true), (1, false)] {
        let s = option(&s, P0, zones);
        let card = if from_library {
            find_in_library(&s, P0, &MU_YANLING).unwrap()
        } else {
            s.find_in_graveyard(P0, &MU_YANLING).unwrap()
        };
        let s = choose(&s, P0, vec![card]);
        assert!(s.find_in_hand(P0, &MU_YANLING).is_some());
        assert_eq!(s.find_in_graveyard(P0, &MU_YANLING).is_some(), from_library);
        assert_eq!(
            find_in_library(&s, P0, &MU_YANLING).is_some(),
            !from_library
        );
    }
}

#[test]
fn jiang_yanggu_makes_one_mowu_at_a_time() {
    let s = Scenario::new()
        .battlefield(P0, &[JIANG_YANGGU, GRIZZLY_BEARS, FOREST, FOREST, FOREST])
        .counters(P0, &JIANG_YANGGU, CounterKind::Loyalty, 2)
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let pumped = resolve_top(&use_ability(&s, P0, &JIANG_YANGGU, "+1", obj(bears)).unwrap());
    assert_eq!(pt(&pumped, bears), (4, 4));
    let big = resolve_top(&use_ability(&s, P0, &JIANG_YANGGU, "−5", obj(bears)).unwrap());
    assert_eq!(pt(&big, bears), (5, 5));
    assert!(big.has_keyword(bears, Keyword::Trample));
    let s = resolve_top(&use_ability(&s, P0, &JIANG_YANGGU, "−1", vec![]).unwrap());
    assert_eq!(named(&s, P0, "Mowu"), 1);
    let s = advance_until(&s, |s| {
        s.turn.number > 2 && s.turn.active_player == P0 && s.turn.step == Step::PrecombatMain
    });
    let s = resolve_top(&use_ability(&s, P0, &JIANG_YANGGU, "−1", vec![]).unwrap());
    assert_eq!(named(&s, P0, "Mowu"), 1, "a creature named Mowu is there");
}

#[test]
fn sacred_white_deer_needs_a_yanggu_planeswalker() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SACRED_WHITE_DEER, MU_YANLING])
        .battlefield(P1, &[JIANG_YANGGU])
        .build();
    assert!(use_ability(&s, P0, &SACRED_WHITE_DEER, "gain 4", vec![]).is_err());
    let s = Scenario::new().battlefield(P0, &[JIANG_YANGGU]).add_to(&s);
    let s = resolve_top(&use_ability(&s, P0, &SACRED_WHITE_DEER, "gain 4", vec![]).unwrap());
    assert_eq!(s.player(P0).life, 24);
}

#[test]
fn reckless_pangolin_and_fire_omen_crane_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RECKLESS_PANGOLIN, FIRE_OMEN_CRANE])
        .battlefield(P1, &[LLANOWAR_ELVES])
        .build();
    let (pangolin, crane) = (bf(&s, P0, &RECKLESS_PANGOLIN), bf(&s, P0, &FIRE_OMEN_CRANE));
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let s = attack(&s, P0, &[pangolin, crane], P1);
    let s = resolve_stack(&choose_targets(&s, P0, obj(elves)));
    assert_eq!(pt(&s, pangolin), (3, 3));
    assert!(s.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
}

#[test]
fn screeching_phoenix_and_hardened_scale_armor_pump() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[SCREECHING_PHOENIX, GRIZZLY_BEARS])
        .hand(P0, &[HARDENED_SCALE_ARMOR])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&use_ability(&s, P0, &SCREECHING_PHOENIX, "{2}{R}", vec![]).unwrap());
    assert_eq!(pt(&s, bears), (3, 2));
    assert_eq!(pt(&s, bf(&s, P0, &SCREECHING_PHOENIX)), (5, 4));
    let s = play(&s, P0, &HARDENED_SCALE_ARMOR, obj(bears));
    assert_eq!(pt(&s, bears), (6, 5));
}

/// A basic land card and a Jiang Yanggu, one of each, from either zone.
#[test]
fn journey_for_the_elixir_finds_one_of_each() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[JOURNEY_FOR_THE_ELIXIR])
        .library(P0, &[FOREST, JIANG_YANGGU, GRIZZLY_BEARS])
        .graveyard(P0, &[ISLAND])
        .build();
    let s = play(&s, P0, &JOURNEY_FOR_THE_ELIXIR, vec![]);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let yanggu = find_in_library(&s, P0, &JIANG_YANGGU).unwrap();
    let island = s.find_in_graveyard(P0, &ISLAND).unwrap();
    let two_lands = GameAction::ChooseObjects {
        player: P0,
        objects: vec![forest, island],
    };
    assert!(apply(&s, two_lands, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![island, yanggu]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_hand(P0, &JIANG_YANGGU).is_some());
    assert_eq!(s.player(P0).library.len(), 2);
}

#[test]
fn purple_crystal_crab_and_nine_tail_white_fox_draw() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[PURPLE_CRYSTAL_CRAB, NINE_TAIL_WHITE_FOX])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let crab = bf(&s, P0, &PURPLE_CRYSTAL_CRAB);
    let s = resolve_stack(&play(&s, P0, &SHOCK, obj(crab)));
    assert_eq!(s.player(P0).hand.len(), 1);
    let fox = bf(&s, P0, &NINE_TAIL_WHITE_FOX);
    let s = resolve_stack(&hit_unblocked(&s, fox));
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn moon_eating_dog_flies_with_a_yanling() {
    let s = Scenario::new()
        .battlefield(P0, &[MOON_EATING_DOG, JIANG_YANGGU])
        .battlefield(P1, &[MU_YANLING])
        .build();
    let dog = bf(&s, P0, &MOON_EATING_DOG);
    assert!(!s.has_keyword(dog, Keyword::Flying));
    let s = Scenario::new().battlefield(P0, &[MU_YANLING]).add_to(&s);
    assert!(s.has_keyword(dog, Keyword::Flying));
}

#[test]
fn dragons_presence_needs_a_creature_in_combat() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .hand(P0, &[DRAGONS_PRESENCE])
        .build();
    let (angel, giant) = (bf(&s, P1, &SERRA_ANGEL), bf(&s, P1, &HILL_GIANT));
    let s = act(&attack(&s, P1, &[angel], P0), GameAction::pass(P1));
    let s = plenty(Scenario::new(), P0).add_to(&s);
    let refused = try_cast(&s, P0, &DRAGONS_PRESENCE, obj(giant), Payment::from_pool());
    assert!(refused.is_err());
    let s = play(&s, P0, &DRAGONS_PRESENCE, obj(angel));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn aggressive_instinct_and_cleansing_screech_deal_damage() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[AGGRESSIVE_INSTINCT, CLEANSING_SCREECH])
        .battlefield(P0, &[FEROCIOUS_ZHENG])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let (zheng, angel) = (bf(&s, P0, &FEROCIOUS_ZHENG), bf(&s, P1, &SERRA_ANGEL));
    let fight = vec![Target::Object(zheng), Target::Object(angel)];
    let s = play(&s, P0, &AGGRESSIVE_INSTINCT, fight);
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(on(&s, zheng));
    let s = play(&s, P0, &CLEANSING_SCREECH, vec![Target::Player(P1)]);
    assert_eq!(s.player(P1).life, 16);
}
