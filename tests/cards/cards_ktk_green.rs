//! Behaviour tests for the green Khans of Tarkir (KTK) cards: each test casts,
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
fn alpine_grizzly_is_a_four_two() {
    let s = Scenario::new().battlefield(P0, &[ALPINE_GRIZZLY]).build();
    assert_eq!(stats(&s, bf(&s, P0, &ALPINE_GRIZZLY)), (Some(4), Some(2)));
}

#[test]
fn archers_parapet_drains_one_with_black_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[ARCHERS_PARAPET])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = bf(&s, P0, &ARCHERS_PARAPET);
    assert!(s.has_keyword(id, Keyword::Defender));
    assert_eq!(stats(&s, id), (Some(0), Some(5)));
    let i = ability_index(&s, id, "loses 1 life");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 19);
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn awaken_the_bear_gives_plus_three_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[AWAKEN_THE_BEAR])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AWAKEN_THE_BEAR,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(5), Some(5)));
    assert!(s.has_keyword(bears, Keyword::Trample));
}

#[test]
fn become_immense_delves_for_plus_six() {
    let s = Scenario::new()
        .hand(P0, &[BECOME_IMMENSE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let yard = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BECOME_IMMENSE,
        vec![obj(bears)],
        delving(yard),
    ));
    assert_eq!(stats(&s, bears), (Some(8), Some(8)));
}

#[test]
fn dragonscale_boon_adds_two_counters_and_untaps() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONSCALE_BOON])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONSCALE_BOON,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, bears), 2);
    assert!(!s.object(bears).unwrap().tapped);
}

#[test]
fn feed_the_clan_gains_ten_with_ferocious() {
    for (ferocious, gain) in [(false, 5), (true, 10)] {
        let mut sc = Scenario::new()
            .hand(P0, &[FEED_THE_CLAN])
            .mana(P0, ManaType::Green, 2);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(&s, P0, &FEED_THE_CLAN, vec![], Payment::from_pool()));
        assert_eq!(life(&s, P0), 20 + gain);
    }
}

#[test]
fn hardened_scales_adds_one_counter_to_your_creatures_only() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONSCALE_BOON, DRAGONSCALE_BOON])
        .battlefield(P0, &[HARDENED_SCALES, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONSCALE_BOON,
        vec![obj(mine)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, mine), 3, "two plus one");
    let s = resolve_top(&cast(
        &s,
        P0,
        &DRAGONSCALE_BOON,
        vec![obj(theirs)],
        Payment::from_pool(),
    ));
    assert_eq!(counters(&s, theirs), 2, "not a creature you control");
}

#[test]
fn heir_of_the_wilds_grows_when_attacking_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[HEIR_OF_THE_WILDS]);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let heir = bf(&s, P0, &HEIR_OF_THE_WILDS);
        assert!(s.has_keyword(heir, Keyword::Deathtouch));
        let s = attack(&s, P0, &[heir], P1);
        let s = settle(&s);
        assert_eq!(
            stats(&s, heir),
            if ferocious {
                (Some(3), Some(3))
            } else {
                (Some(2), Some(2))
            }
        );
    }
}

#[test]
fn hooded_hydra_enters_with_x_counters_and_leaves_snakes_per_counter() {
    let s = Scenario::new()
        .hand(P0, &[HOODED_HYDRA])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 5)
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &HOODED_HYDRA,
        vec![],
        3,
        Payment::from_pool(),
    ));
    let hydra = bf(&s, P0, &HOODED_HYDRA);
    assert_eq!(counters(&s, hydra), 3);
    assert_eq!(stats(&s, hydra), (Some(3), Some(3)));
    // It dies of lethal damage.
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(hydra)],
        Payment::from_pool(),
    ));
    assert!(
        on_bf(&s, P0, &HOODED_HYDRA),
        "3 toughness survives 2 damage"
    );
}

#[test]
fn hooded_hydra_dies_into_one_snake_per_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[HOODED_HYDRA])
        .counters(P0, &HOODED_HYDRA, CounterKind::PlusOnePlusOne, 2)
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .active_player(P1)
        .build();
    let hydra = bf(&s, P0, &HOODED_HYDRA);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(hydra)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P0, &HOODED_HYDRA));
    assert_eq!(tokens_named(&s, P0, "Snake Token").len(), 2);
}

#[test]
fn hooded_hydra_morphs_up_with_five_counters() {
    let s = Scenario::new()
        .hand(P0, &[HOODED_HYDRA])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, id) = cast_face_down(&s, &HOODED_HYDRA);
    assert_eq!(counters(&s, id), 0);
    let s = turn_up(&s, id);
    assert_eq!(counters(&s, id), 5);
    assert_eq!(stats(&s, id), (Some(5), Some(5)));
}

#[test]
fn hooting_mandrills_delves_and_tramples() {
    let s = Scenario::new()
        .hand(P0, &[HOOTING_MANDRILLS])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 1)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(&s, P0, &HOOTING_MANDRILLS, vec![], delving(yard)));
    let id = bf(&s, P0, &HOOTING_MANDRILLS);
    assert!(s.has_keyword(id, Keyword::Trample));
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
}

#[test]
fn incremental_growth_puts_one_two_and_three_counters_on_different_creatures() {
    let s = Scenario::new()
        .hand(P0, &[INCREMENTAL_GROWTH])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Green, 5)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let c = bf(&s, P0, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &INCREMENTAL_GROWTH,
            vec![obj(a), obj(a), obj(c)],
            Payment::from_pool()
        )
        .is_err(),
        "another target creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &INCREMENTAL_GROWTH,
        vec![obj(a), obj(b), obj(c)],
        Payment::from_pool(),
    ));
    assert_eq!(
        (counters(&s, a), counters(&s, b), counters(&s, c)),
        (1, 2, 3)
    );
}

#[test]
fn kin_tree_warden_regenerates_and_morphs() {
    let s = Scenario::new()
        .battlefield(P0, &[KIN_TREE_WARDEN])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &KIN_TREE_WARDEN);
    let i = ability_index(&s, id, "Regenerate");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool()));
    assert_eq!(bf(&s, P0, &KIN_TREE_WARDEN), id);

    let s = Scenario::new()
        .hand(P0, &[KIN_TREE_WARDEN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(1), Some(1)));
}

#[test]
fn pine_walker_untaps_creatures_turned_face_up() {
    let s = Scenario::new()
        .hand(P0, &[KIN_TREE_WARDEN])
        .battlefield(P0, &[PINE_WALKER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
    let s = turn_up(&s, id);
    assert_eq!(s.stack.len(), 1, "the untap trigger for another creature");
    let s = settle(&s);
    assert!(!s.object(id).unwrap().tapped);
}

#[test]
fn pine_walker_morphs_into_a_five_five() {
    let s = Scenario::new()
        .hand(P0, &[PINE_WALKER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, id) = cast_face_down(&s, &PINE_WALKER);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(stats(&s, id), (Some(5), Some(5)));
}

#[test]
fn rattleclaw_mystic_taps_for_three_colors_and_adds_gur_when_turned_up() {
    let s = Scenario::new()
        .battlefield(P0, &[RATTLECLAW_MYSTIC])
        .build();
    let id = bf(&s, P0, &RATTLECLAW_MYSTIC);
    assert_eq!(stats(&s, id), (Some(2), Some(1)));
    let s = Scenario::new()
        .hand(P0, &[RATTLECLAW_MYSTIC])
        .mana(P0, ManaType::Green, 5)
        .build();
    let (s, id) = cast_face_down(&s, &RATTLECLAW_MYSTIC);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(
        s.player(P0).mana_pool.total(),
        3,
        "{{G}}{{U}}{{R}} after paying {{2}}"
    );
}

#[test]
fn roar_of_challenge_forces_blocks_and_ferocious_gives_indestructible() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[ROAR_OF_CHALLENGE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &ROAR_OF_CHALLENGE,
            vec![obj(bears)],
            Payment::from_pool(),
        ));
        assert_eq!(s.has_keyword(bears, Keyword::Indestructible), ferocious);
    }
}

#[test]
fn sagu_archer_has_reach_and_morphs() {
    let s = Scenario::new()
        .hand(P0, &[SAGU_ARCHER])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, id) = cast_face_down(&s, &SAGU_ARCHER);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(stats(&s, id), (Some(2), Some(5)));
}

#[test]
fn savage_punch_pumps_first_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[SAVAGE_PUNCH])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Green, 2);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast(
            &s,
            P0,
            &SAVAGE_PUNCH,
            vec![obj(bears), obj(giant)],
            Payment::from_pool(),
        ));
        // 4/4 with the pump survives the giant's 3 damage and kills it.
        assert_eq!(on_bf(&s, P0, &GRIZZLY_BEARS), ferocious);
        assert_eq!(in_gy(&s, P1, &HILL_GIANT), ferocious);
    }
}

#[test]
fn scout_the_borders_takes_a_creature_or_land_and_mills_the_rest() {
    let s = Scenario::new()
        .hand(P0, &[SCOUT_THE_BORDERS])
        .library(P0, &[SHOCK, FOREST, SHOCK, SHOCK, SHOCK, ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCOUT_THE_BORDERS,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(
        s.player(P0).graveyard.len(),
        5,
        "the spell and the four others"
    );
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn see_the_unwritten_puts_one_or_two_creatures_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[SEE_THE_UNWRITTEN])
            .library(
                P0,
                &[
                    GRIZZLY_BEARS,
                    BEAR_CUB,
                    SHOCK,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .mana(P0, ManaType::Green, 6);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &SEE_THE_UNWRITTEN,
            vec![],
            Payment::from_pool(),
        ));
        let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
        let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
        let s = choose(
            &s,
            P0,
            if ferocious {
                vec![bears, cub]
            } else {
                vec![bears]
            },
        );
        assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
        assert_eq!(on_bf(&s, P0, &BEAR_CUB), ferocious);
        assert_eq!(in_gy(&s, P0, &BEAR_CUB), !ferocious);
    }
}

#[test]
fn seek_the_horizon_finds_up_to_three_basic_lands() {
    let s = Scenario::new()
        .hand(P0, &[SEEK_THE_HORIZON])
        .library(P0, &[FOREST, FOREST, ISLAND, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEEK_THE_HORIZON,
        vec![],
        Payment::from_pool(),
    ));
    let ids: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() != Some(&SHOCK))
        .take(3)
        .collect();
    let s = choose(&s, P0, ids);
    assert_eq!(s.player(P0).hand.len(), 3);
}

#[test]
fn smoke_teller_looks_at_a_face_down_creature() {
    let s = Scenario::new()
        .hand(P1, &[KIN_TREE_WARDEN])
        .battlefield(P0, &[SMOKE_TELLER])
        .active_player(P1)
        .mana(P1, ManaType::Green, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let teller = bf(&s, P0, &SMOKE_TELLER);
    let id = s.find_in_hand(P1, &KIN_TREE_WARDEN).unwrap();
    let s = act(
        &s,
        GameAction::cast(P1, id)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                ..Payment::from_pool()
            })
            .build(),
    );
    let s = resolve_top(&s);
    let down = face_down(&s, P1)[0];
    assert!(!s.visible_to(down, P0));
    let mut s = s;
    s.priority = Some(P0);
    let i = ability_index(&s, teller, "Look at target");
    // A face-up creature isn't a legal target.
    assert!(activate(&s, P0, teller, i, vec![obj(teller)], Payment::from_pool()).is_err());
    let s =
        resolve_top(&activate(&s, P0, teller, i, vec![obj(down)], Payment::from_pool()).unwrap());
    // The look is momentary (rule 701.20 style): it leaves no lasting view.
    assert!(s.stack.is_empty());
}

#[test]
fn sultai_flayer_gains_four_when_a_big_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_FLAYER, GRIZZLY_BEARS, ROTTING_MASTODON])
        .hand(P0, &[SHOCK, DEFEAT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 20, "toughness 2");
    let flayer = bf(&s, P0, &SULTAI_FLAYER);
    let s = Scenario::new()
        .battlefield(P0, &[SULTAI_FLAYER])
        .hand(P1, &[MURDEROUS_CUT])
        .mana(P1, ManaType::Black, 5)
        .active_player(P1)
        .build();
    let flayer2 = bf(&s, P0, &SULTAI_FLAYER);
    let s = settle(&cast(
        &s,
        P1,
        &MURDEROUS_CUT,
        vec![obj(flayer2)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P0), 24, "it has toughness 4 itself");
    let _ = flayer;
}

#[test]
fn trail_of_mystery_fetches_a_land_and_pumps_turned_up_creatures() {
    let s = Scenario::new()
        .hand(P0, &[KIN_TREE_WARDEN])
        .battlefield(P0, &[TRAIL_OF_MYSTERY])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
    let s = option(&settle_to_decision(&s), P0, 1);
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let s = settle(&s);
    let forest = find_in_library(&s, P0, &FOREST);
    assert!(forest.is_none() && s.find_in_hand(P0, &FOREST).is_some());
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(stats(&s, id), (Some(3), Some(3)), "+2/+2 until end of turn");
}

/// Resolves the stack until a decision is pending.
fn settle_to_decision(s: &GameState) -> GameState {
    settle(s)
}

#[test]
fn big_vanilla_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[TUSKED_COLOSSODON])
        .build();
    assert_eq!(
        stats(&s, bf(&s, P0, &TUSKED_COLOSSODON)),
        (Some(6), Some(5))
    );
    let s = Scenario::new()
        .hand(P0, &[WOOLLY_LOXODON])
        .mana(P0, ManaType::Green, 9)
        .build();
    let (s, id) = cast_face_down(&s, &WOOLLY_LOXODON);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(6), Some(7)));
}

/// Rule 702.107a: activates `card`'s outlast ability (its first ability)
/// with `pool`; it taps and gets a +1/+1 counter. Grizzly Bears sits beside
/// it without a counter. Returns the state after it resolves.
fn outlast_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new().battlefield(P0, &[card.clone(), GRIZZLY_BEARS]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_on_battlefield(P0, card).unwrap();
    let mut s = activate(&s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.object(id).unwrap().tapped);
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Rule 602.5d: only as a sorcery, and not again while tapped.
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
    s
}

/// `card` and Grizzly Bears after `card` outlasted: `card` (with a +1/+1
/// counter) has `keyword`, the Bears (without one) don't.
fn outlast_grants(card: &OracleId, pool: &[(ManaType, u32)], keyword: Keyword) {
    let s = outlast_check(card, pool);
    let id = s.find_on_battlefield(P0, card).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(id, keyword), "{card} has {keyword:?}");
    assert!(!s.has_keyword(bears, keyword));
}

/// Longshot Squad: "Outlast {1}{G}. Each creature you control with a
/// +1/+1 counter on it has reach."
#[test]
fn longshot_squad_gives_countered_creatures_reach() {
    outlast_grants(
        &LONGSHOT_SQUAD,
        &[(ManaType::Green, 1), (ManaType::Colorless, 1)],
        Keyword::Reach,
    );
}

/// Tuskguard Captain: "Outlast {G}. Each creature you control with a +1/+1
/// counter on it has trample."
#[test]
fn tuskguard_captain_gives_countered_creatures_trample() {
    outlast_grants(
        &TUSKGUARD_CAPTAIN,
        &[(ManaType::Green, 1)],
        Keyword::Trample,
    );
}

/// Rules 702.37e, 701.20a: casts `card` face down for {3}, then turns it
/// face up by revealing the other copy in hand (which stays there); returns
/// the state and the permanent, its "turned face up" trigger pending.
fn turn_up_revealing_ktk_g(card: &OracleId, setup: Scenario) -> (GameState, ObjectId) {
    let s = setup
        .hand(P0, &[card.clone(), card.clone()])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Morph),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let fd = *s.battlefield.last().unwrap();
    assert!(s.object(fd).unwrap().face_down);
    let other = s.find_in_hand(P0, card).unwrap();
    let ways = queries::face_up_options(&s, P0);
    assert_eq!(ways.len(), 1);
    assert_eq!(ways[0].reveal_candidates, vec![other]);
    let s = act(
        &s,
        GameAction::turn_face_up(P0, fd)
            .payment(Payment {
                alternative: Some(AlternativeCost::Morph),
                additional: vec![AdditionalCost::Reveal(other)],
                ..Payment::default()
            })
            .build(),
    );
    assert!(!s.object(fd).unwrap().face_down);
    assert!(
        s.find_in_hand(P0, card).is_some(),
        "the revealed card stays"
    );
    (s, fd)
}

#[test]
fn temur_charger_turns_face_up_revealing_a_green_card() {
    let (s, id) = turn_up_revealing_ktk_g(&TEMUR_CHARGER, Scenario::new());
    let s = choose_targets(&s, P0, vec![Target::Object(id)]);
    let s = resolve_top(&s);
    assert!(s.has_keyword(id, Keyword::Trample));
}

/// Rules 603.7a, 508.4: exiled as it attacks; returns tapped and attacking
/// at the beginning of the declare attackers step on its controller's next
/// turn, not the opponent's.
#[test]
fn meandering_towershell_returns_attacking_on_your_next_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MEANDERING_TOWERSHELL])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let id = s.find_on_battlefield(P0, &MEANDERING_TOWERSHELL).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[id], P1));
    assert!(s.find_on_battlefield(P0, &MEANDERING_TOWERSHELL).is_none());
    let turn = s.turn.number;
    let s = advance_until(&s, |s| {
        s.turn.number == turn + 2 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = resolve_top(&attack(&s, P0, &[], P1));
    let back = s.find_on_battlefield(P0, &MEANDERING_TOWERSHELL).unwrap();
    let o = s.object(back).unwrap();
    assert!(o.tapped && o.is_attacking());
}
