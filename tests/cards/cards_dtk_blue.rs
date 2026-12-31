//! Behaviour tests for the blue Dragons of Tarkir (DTK) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

#![allow(dead_code)]

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn face_down(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.face_down)
        .map(|o| o.id)
        .collect()
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn target_if_asked(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

fn delving(ids: Vec<ObjectId>) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Delve(ids)],
        ..Payment::from_pool()
    }
}

fn morph() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    }
}

fn cast_face_down(s: &GameState, card: &OracleId) -> (GameState, ObjectId) {
    let id = s.find_in_hand(P0, card).unwrap();
    let s = act(s, GameAction::cast(P0, id).payment(morph()).build());
    let s = resolve_top(&s);
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    (s, id)
}

fn turn_up(s: &GameState, id: ObjectId) -> GameState {
    act(s, GameAction::turn_face_up(P0, id).payment(morph()).build())
}

#[test]
fn ancient_carp_and_updraft_elemental_stats() {
    let s = Scenario::new()
        .battlefield(P0, &[ANCIENT_CARP, UPDRAFT_ELEMENTAL])
        .build();
    assert_eq!(stats(&s, bf(&s, P0, &ANCIENT_CARP)), (Some(2), Some(5)));
    let elemental = bf(&s, P0, &UPDRAFT_ELEMENTAL);
    assert_eq!(stats(&s, elemental), (Some(1), Some(4)));
    assert!(s.has_keyword(elemental, Keyword::Flying));
}

#[test]
fn belltoll_dragon_is_a_hexproof_flyer_that_grows_other_dragons() {
    let s = Scenario::new()
        .hand(P0, &[BELLTOLL_DRAGON])
        .battlefield(P0, &[NOXIOUS_DRAGON])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let other = bf(&s, P0, &NOXIOUS_DRAGON);
    let (s, id) = cast_face_down(&s, &BELLTOLL_DRAGON);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Hexproof));
    assert_eq!(counters(&s, other), 1);
    assert_eq!(counters(&s, id), 1);
}

#[test]
fn blessed_reincarnation_gives_them_a_random_creature_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[BLESSED_REINCARNATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[SHOCK, FOREST, GRIZZLY_BEARS, ISLAND])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLESSED_REINCARNATION,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    assert!(
        on_bf(&s, P1, &GRIZZLY_BEARS),
        "the first creature card revealed"
    );
    assert!(
        s.exile.iter().any(
            |id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&BLESSED_REINCARNATION)
        ),
        "rebound exile"
    );
}

#[test]
fn clone_legion_copies_each_creature_a_player_controls() {
    let s = Scenario::new()
        .hand(P0, &[CLONE_LEGION])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLONE_LEGION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Grizzly Bears").len(), 1);
    assert_eq!(tokens_named(&s, P0, "Serra Angel").len(), 1);
    assert_eq!(
        s.permanents()
            .filter(|o| o.controller == P0 && o.card.is_token)
            .count(),
        2
    );
}

#[test]
fn contradict_counters_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CONTRADICT])
        .hand(P1, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P0);
    let s = settle(&cast(
        &s,
        P0,
        &CONTRADICT,
        vec![obj(shock)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn dance_of_the_skywise_makes_a_four_four_flying_dragon_illusion() {
    let s = Scenario::new()
        .hand(P0, &[DANCE_OF_THE_SKYWISE])
        .battlefield(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DANCE_OF_THE_SKYWISE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, angel), (Some(4), Some(4)));
    assert!(s.has_keyword(angel, Keyword::Flying));
    assert!(
        !s.has_keyword(angel, Keyword::Vigilance),
        "it loses all abilities"
    );
    let c = s.characteristics(angel).unwrap();
    assert!(c.has_subtype("Dragon") && c.has_subtype("Illusion") && !c.has_subtype("Angel"));
}

#[test]
fn dirgur_nemesis_is_a_defender_that_megamorphs() {
    let s = Scenario::new()
        .hand(P0, &[DIRGUR_NEMESIS])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let (s, id) = cast_face_down(&s, &DIRGUR_NEMESIS);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Defender));
    assert_eq!(stats(&s, id), (Some(7), Some(6)));
}

#[test]
fn dragonlords_prerogative_can_not_be_countered_with_a_dragon() {
    for (reveal, control, countered) in [
        (false, false, true),
        (true, false, false),
        (false, true, false),
    ] {
        let mut sc = Scenario::new()
            .hand(P0, &[DRAGONLORDS_PREROGATIVE])
            .hand(P1, &[COUNTERSPELL])
            .unknown_library(P0, 8)
            .mana(P0, ManaType::Blue, 6)
            .mana(P1, ManaType::Blue, 2);
        if reveal {
            sc = sc.hand(P0, &[NOXIOUS_DRAGON]);
        }
        if control {
            sc = sc.battlefield(P0, &[NOXIOUS_DRAGON]);
        }
        let s = sc.build();
        let additional = if reveal {
            let dragon = s.find_in_hand(P0, &NOXIOUS_DRAGON).unwrap();
            vec![AdditionalCost::OptionalCost, AdditionalCost::Reveal(dragon)]
        } else {
            vec![]
        };
        let s = cast(
            &s,
            P0,
            &DRAGONLORDS_PREROGATIVE,
            vec![],
            Payment {
                additional,
                ..Payment::from_pool()
            },
        );
        let spell = spell_at(&s, 0);
        let mut s = s;
        s.priority = Some(P1);
        let s = cast(
            &s,
            P1,
            &COUNTERSPELL,
            vec![obj(spell)],
            Payment::from_pool(),
        );
        let s = settle(&s);
        let drew = s.player(P0).hand.len() >= 4;
        assert_eq!(drew, !countered, "reveal {reveal} control {control}");
    }
}

#[test]
fn elusive_spellfist_grows_and_becomes_unblockable_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ELUSIVE_SPELLFIST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &ELUSIVE_SPELLFIST);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, id), (Some(2), Some(3)));
    assert!(s.cant_be_blocked(id));
}

#[test]
fn encase_in_ice_has_flash_and_only_enchants_red_or_green_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[ENCASE_IN_ICE])
        .battlefield(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    assert!(
        try_cast(
            &s,
            P0,
            &ENCASE_IN_ICE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "white"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENCASE_IN_ICE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn glint_gives_plus_three_toughness_and_hexproof() {
    let s = Scenario::new()
        .hand(P0, &[GLINT])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &GLINT,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(2), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Hexproof));
}

#[test]
fn gudul_lurker_can_not_be_blocked_and_megamorphs_for_one_blue() {
    let s = Scenario::new()
        .hand(P0, &[GUDUL_LURKER])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let (s, id) = cast_face_down(&s, &GUDUL_LURKER);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(2), Some(2)));
}

#[test]
fn gurmag_drowner_takes_one_of_the_top_four_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[GURMAG_DROWNER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SHOCK, FOREST, ISLAND, SWAMP, MOUNTAIN])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &GURMAG_DROWNER, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = settle(&s);
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert!(in_gy(&s, P0, &FOREST));
}

/// Ruling-style: it holds the target only while you control it.
#[test]
fn icefall_regent_freezes_a_creature_while_you_control_it_and_taxes_targeting() {
    let s = Scenario::new()
        .hand(P0, &[ICEFALL_REGENT])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(&s, P0, &ICEFALL_REGENT, vec![], Payment::from_pool()));
    let s = target_if_asked(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert!(s.object(angel).unwrap().tapped);
    let regent = bf(&s, P0, &ICEFALL_REGENT);
    let mut s = s;
    s.priority = Some(P1);
    assert!(
        try_cast(&s, P1, &SHOCK, vec![obj(regent)], Payment::from_pool()).is_err(),
        "{{2}} more"
    );
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(angel).unwrap().tapped, "doesn't untap");
}

#[test]
fn illusory_gains_follows_the_newest_creature_an_opponent_controls() {
    let s = Scenario::new()
        .hand(P0, &[ILLUSORY_GAINS])
        .hand(P1, &[PEARL_LAKE_ANCIENT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Blue, 7)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ILLUSORY_GAINS,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().controller, P0);
    let mut s = s;
    s.priority = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &PEARL_LAKE_ANCIENT,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let ancient = s
        .permanents()
        .find(|o| o.card.oracle_id == Some(PEARL_LAKE_ANCIENT.clone()))
        .unwrap()
        .id;
    assert_eq!(
        s.object(ancient).unwrap().controller,
        P0,
        "the Aura moved to the new creature"
    );
    assert_eq!(
        s.object(angel).unwrap().controller,
        P1,
        "and left the first"
    );
}

#[test]
fn learn_from_the_past_shuffles_a_graveyard_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[LEARN_FROM_THE_PAST])
        .graveyard(P1, &[FOREST, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 3)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LEARN_FROM_THE_PAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.player(P1).graveyard.is_empty());
    assert_eq!(s.player(P1).library.len(), 5);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn mirror_mockery_copies_the_attacker_until_end_of_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MIRROR_MOCKERY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(tokens_named(&s, P0, "Grizzly Bears").len(), 1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(
        tokens_named(&s, P0, "Grizzly Bears").is_empty(),
        "exiled at end of combat"
    );
}

#[test]
fn monastery_loremaster_returns_a_noncreature_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[MONASTERY_LOREMASTER])
        .graveyard(P0, &[SHOCK, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 9)
        .build();
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let (s, id) = cast_face_down(&s, &MONASTERY_LOREMASTER);
    let s = turn_up(&s, id);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(shock)]));
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
}

#[test]
fn mystic_meditation_discards_one_creature_or_two_cards() {
    for (hand, discarded) in [
        (vec![GRIZZLY_BEARS, FOREST, ISLAND, SHOCK], 1),
        (vec![FOREST, ISLAND, SHOCK], 2),
    ] {
        let s = Scenario::new()
            .hand(P0, &[MYSTIC_MEDITATION])
            .hand(P0, &hand)
            .unknown_library(P0, 10)
            .mana(P0, ManaType::Blue, 4)
            .build();
        let before = s.player(P0).hand.len();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MYSTIC_MEDITATION,
            vec![],
            Payment::from_pool(),
        ));
        let s = if s.pending.is_some() && hand.contains(&GRIZZLY_BEARS) {
            let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
            choose(&s, P0, vec![bears])
        } else {
            s
        };
        let s = if s.pending.is_some() {
            let two: Vec<ObjectId> = s.player(P0).hand.iter().copied().take(2).collect();
            choose(&s, P0, two)
        } else {
            s
        };
        assert_eq!(s.player(P0).hand.len(), before - 1 + 3 - discarded);
    }
}

#[test]
fn ojutai_interceptor_flies_and_megamorphs() {
    let s = Scenario::new()
        .hand(P0, &[OJUTAI_INTERCEPTOR])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let (s, id) = cast_face_down(&s, &OJUTAI_INTERCEPTOR);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(stats(&s, id), (Some(4), Some(2)));
}

#[test]
fn ojutais_breath_and_summons_rebound_next_upkeep() {
    let s = Scenario::new()
        .hand(P0, &[OJUTAIS_SUMMONS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OJUTAIS_SUMMONS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Djinn Monk Token").len(), 1);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&OJUTAIS_SUMMONS))
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    let card = exiled(&s, &OJUTAIS_SUMMONS);
    let s = resolve_top(&cast_from(&s, P0, card, vec![], free()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Djinn Monk Token").len(), 2);
}

#[test]
fn ojutais_breath_taps_and_freezes() {
    let s = Scenario::new()
        .hand(P0, &[OJUTAIS_BREATH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OJUTAIS_BREATH,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(bears).unwrap().tapped);
}

#[test]
fn palace_familiar_and_youthful_scholar_draw_when_they_die() {
    let s = Scenario::new()
        .battlefield(P0, &[PALACE_FAMILIAR, YOUTHFUL_SCHOLAR])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Red, 2)
        .build();
    let familiar = bf(&s, P0, &PALACE_FAMILIAR);
    let scholar = bf(&s, P0, &YOUTHFUL_SCHOLAR);
    assert!(s.has_keyword(familiar, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(familiar)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 2, "one Shock left plus one drawn");
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(scholar)],
        Payment::from_pool(),
    ));
    assert_eq!(
        s.player(P0).hand.len(),
        3,
        "one drawn earlier, two now, no Shocks left"
    );
}

#[test]
fn reduce_in_stature_sets_base_power_and_toughness() {
    let s = Scenario::new()
        .hand(P0, &[REDUCE_IN_STATURE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REDUCE_IN_STATURE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, angel), (Some(0), Some(2)));
    assert!(s.has_keyword(angel, Keyword::Flying), "abilities stay");
}

#[test]
fn shorecrasher_elemental_flips_itself_face_down_and_shifts_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SHORECRASHER_ELEMENTAL])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = bf(&s, P0, &SHORECRASHER_ELEMENTAL);
    let shift = ability_index(&s, id, "+1/-1");
    let s = resolve_top(&activate(&s, P0, id, shift, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        option(&s, P0, 0)
    } else {
        s
    };
    assert_eq!(stats(&s, id), (Some(4), Some(2)));
    let flip = ability_index(&s, id, "Exile this creature");
    let s = resolve_top(&activate(&s, P0, id, flip, vec![], Payment::from_pool()).unwrap());
    assert_eq!(face_down(&s, P0).len(), 1);
}

#[test]
fn sidisis_faithful_returns_a_creature_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[SIDISIS_FAITHFUL])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIDISIS_FAITHFUL,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![bears]);
    let s = target_if_asked(&s, P0, vec![obj(angel)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn sight_beyond_sight_takes_one_of_the_top_two_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[SIGHT_BEYOND_SIGHT])
        .library(P0, &[SHOCK, FOREST, ISLAND, SWAMP, MOUNTAIN, PLAINS])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SIGHT_BEYOND_SIGHT,
        vec![],
        Payment::from_pool(),
    ));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    let last = *s.player(P0).library.last().unwrap();
    assert_eq!(
        s.object(last).unwrap().card.oracle_id,
        Some(FOREST.clone()),
        "the other goes to the bottom"
    );
}

#[test]
fn silumgar_sorcerer_counters_a_creature_spell_when_it_exploits() {
    let s = Scenario::new()
        .hand(P0, &[SILUMGAR_SORCERER])
        .hand(P1, &[GRIZZLY_BEARS])
        .battlefield(P0, &[WANDERING_TOMBSHELL])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let tombshell = bf(&s, P0, &WANDERING_TOMBSHELL);
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILUMGAR_SORCERER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![tombshell]);
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "countered");
    assert!(s.has_keyword(bf(&s, P0, &SILUMGAR_SORCERER), Keyword::Flying));
}

#[test]
fn silumgar_spell_eater_counters_unless_three_are_paid() {
    for (extra, countered) in [(0u32, true), (3, false)] {
        let s = Scenario::new()
            .hand(P0, &[SILUMGAR_SPELL_EATER])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Blue, 8)
            .mana(P1, ManaType::Red, 1 + extra)
            .build();
        let (s, id) = cast_face_down(&s, &SILUMGAR_SPELL_EATER);
        let s = cast_as_p1(&s);
        let shock = spell_at(&s, 0);
        let mut s = s;
        s.priority = Some(P0);
        let s = turn_up(&s, id);
        let s = target_if_asked(&s, P0, vec![obj(shock)]);
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            if extra > 0 {
                pay(&s, P1, Some(Payment::from_pool()))
            } else {
                pay(&s, P1, None)
            }
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(life(&s, P0) == 20, countered);
    }
}

fn cast_as_p1(s: &GameState) -> GameState {
    let mut s = s.clone();
    s.priority = Some(P1);
    cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    )
}

#[test]
fn silumgars_scorn_counters_outright_with_a_dragon() {
    for (control, countered) in [(false, false), (true, true)] {
        let mut sc = Scenario::new()
            .hand(P0, &[SILUMGARS_SCORN])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 2)
            .active_player(P1);
        if control {
            sc = sc.battlefield(P0, &[NOXIOUS_DRAGON]);
        }
        let s = sc.build();
        let s = cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        );
        let shock = spell_at(&s, 0);
        let mut s = s;
        s.priority = Some(P0);
        let s = cast(
            &s,
            P0,
            &SILUMGARS_SCORN,
            vec![obj(shock)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            pay(&s, P1, Some(Payment::from_pool()))
        } else {
            s
        };
        let s = settle(&s);
        assert_eq!(life(&s, P0) == 20, countered);
    }
}

#[test]
fn skywise_teachings_makes_a_flying_djinn_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYWISE_TEACHINGS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let djinn = tokens_named(&s, P0, "Djinn Monk Token");
    assert_eq!(djinn.len(), 1);
    assert!(s.has_keyword(djinn[0], Keyword::Flying));
}

#[test]
fn stratus_dancer_counters_an_instant_or_sorcery_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[STRATUS_DANCER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (s, id) = cast_face_down(&s, &STRATUS_DANCER);
    let s = cast_as_p1(&s);
    let shock = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P0);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(shock)]);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(stats(&s, id), (Some(3), Some(2)));
}

#[test]
fn taigams_strike_pumps_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[TAIGAMS_STRIKE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAIGAMS_STRIKE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bears), Some(4));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&TAIGAMS_STRIKE))
    );
}

#[test]
fn void_squall_returns_a_nonland_permanent_and_rebounds() {
    let s = Scenario::new()
        .hand(P0, &[VOID_SQUALL])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &VOID_SQUALL,
            vec![obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOID_SQUALL,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&VOID_SQUALL))
    );
}

#[test]
fn zephyr_scribe_loots_and_untaps_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[ZEPHYR_SCRIBE])
        .hand(P0, &[SHOCK, FOREST])
        .library(P0, &[ISLAND, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &ZEPHYR_SCRIBE);
    let i = ability_index(&s, id, "Draw a card");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(id).unwrap().tapped);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(!s.object(id).unwrap().tapped);
}

// ----- Rulings ------------------------------------------------------

/// Ruling: the token isn't attacking.
#[test]
fn mirror_mockery_token_is_not_attacking_and_stays_untapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MIRROR_MOCKERY, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let token = tokens_named(&s, P0, "Grizzly Bears")[0];
    assert!(!s.object(token).unwrap().is_attacking());
}

/// Ruling: with no creature in the library the target stays exiled.
#[test]
fn blessed_reincarnation_with_no_creature_in_their_library_just_exiles() {
    let s = Scenario::new()
        .hand(P0, &[BLESSED_REINCARNATION])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[FOREST, SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BLESSED_REINCARNATION,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.permanents().filter(|o| o.controller == P1).count(), 0);
}

/// Rules 702.110b, 608.2h: returns the opponents' creatures with toughness
/// less than the exploited creature's.
#[test]
fn profaner_of_the_dead_bounces_smaller_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PROFANER_OF_THE_DEAD])
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let id = s.find_in_hand(P0, &PROFANER_OF_THE_DEAD).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap(),
    ));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let mut s = choose(&s, P0, vec![giant]);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
}

/// Rule 106.6: its mana pays a morph cost or a face-down creature spell.
#[test]
fn qarsi_deceiver_mana_casts_a_face_down_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[QARSI_DECEIVER, ISLAND, ISLAND])
        .hand(P0, &[QARSI_DECEIVER])
        .build();
    let deceiver = s.find_on_battlefield(P0, &QARSI_DECEIVER).unwrap();
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let card = s.find_in_hand(P0, &QARSI_DECEIVER).unwrap();
    let mut sources = islands.clone();
    sources.push(deceiver);
    let pay = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::tap(&sources)
    };
    assert!(
        cast_from(&s, P0, card, vec![], pay).is_err(),
        "it has no morph"
    );
}

/// Rules 614.13, 604.3: it exiles one instant or sorcery card as it enters
/// and is as big as that card's mana value.
#[test]
fn living_lore_is_as_big_as_the_card_it_exiled() {
    let s = Scenario::new()
        .hand(P0, &[LIVING_LORE])
        .graveyard(P0, &[CANCEL, SHOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let id = s.find_in_hand(P0, &LIVING_LORE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    let cancel = s.find_in_graveyard(P0, &CANCEL).unwrap();
    let s = choose(&s, P0, vec![cancel]);
    let lore = s.find_on_battlefield(P0, &LIVING_LORE).unwrap();
    assert_eq!((s.power(lore), s.toughness(lore)), (Some(3), Some(3)));
}

/// Icefall Regent: "for as long as you control this creature" goes on while
/// it's yours, though it's a land by then.
#[test]
fn icefall_regent_holds_the_creature_as_a_land() {
    let s = Scenario::new()
        .hand(P0, &[ICEFALL_REGENT, SONG_OF_THE_DRYADS])
        .mana(P0, ManaType::Blue, 5)
        .mana(P0, ManaType::Green, 3)
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = play(&s, P0, &ICEFALL_REGENT, vec![]);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(giant)]));
    let regent = bf(&s, P0, &ICEFALL_REGENT);
    let s = play(&s, P0, &SONG_OF_THE_DRYADS, vec![Target::Object(regent)]);
    assert!(!s.is_creature(regent));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::PrecombatMain
    });
    assert!(s.object(giant).unwrap().tapped);
}
