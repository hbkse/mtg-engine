//! Behaviour tests for the green Fate Reforged (FRF) cards: each test casts,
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

fn to_my_upkeep(s: &GameState, turn: u32) -> GameState {
    advance_until(s, |s| {
        s.turn.number == turn && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn abzan_beastmaster_draws_only_with_the_greatest_toughness() {
    // Mine is the toughest (a tie counts); theirs is tougher otherwise.
    for (theirs, draws) in [(GRIZZLY_BEARS, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[ABZAN_BEASTMASTER, GRIZZLY_BEARS])
            .battlefield(P1, std::slice::from_ref(&theirs))
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = to_my_upkeep(&s, 3);
        let s = settle(&s);
        // Turn 3's draw step hasn't happened: only the trigger's card.
        assert_eq!(s.player(P0).hand.len(), usize::from(draws), "{theirs}");
    }
}

#[test]
fn abzan_kin_guard_has_lifelink_with_a_white_or_black_permanent() {
    let s = Scenario::new().battlefield(P0, &[ABZAN_KIN_GUARD]).build();
    assert!(!s.has_keyword(bf(&s, P0, &ABZAN_KIN_GUARD), Keyword::Lifelink));
    let s = Scenario::new()
        .battlefield(P0, &[ABZAN_KIN_GUARD, SERRA_ANGEL])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &ABZAN_KIN_GUARD), Keyword::Lifelink));
}

#[test]
fn ainok_guide_grows_or_puts_a_basic_land_on_top() {
    let s = Scenario::new()
        .hand(P0, &[AINOK_GUIDE])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AINOK_GUIDE, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 0));
    let id = bf(&s, P0, &AINOK_GUIDE);
    assert_eq!(counters(&s, id), 1);

    let s = Scenario::new()
        .hand(P0, &[AINOK_GUIDE])
        .library(P0, &[SHOCK, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &AINOK_GUIDE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = settle(&s);
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(FOREST.clone()));
}

#[test]
fn ambush_krotiq_returns_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[AMBUSH_KROTIQ])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &AMBUSH_KROTIQ, vec![], Payment::from_pool()));
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let id = bf(&s, P0, &AMBUSH_KROTIQ);
    assert!(s.has_keyword(id, Keyword::Trample));
}

#[test]
fn ambush_krotiq_returns_itself_when_alone() {
    let s = Scenario::new()
        .hand(P0, &[AMBUSH_KROTIQ])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = settle(&cast(&s, P0, &AMBUSH_KROTIQ, vec![], Payment::from_pool()));
    assert!(on_bf(&s, P0, &AMBUSH_KROTIQ), "\"another\": it stays");
}

#[test]
fn arashin_war_beast_manifests_when_it_damages_blockers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARASHIN_WAR_BEAST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let beast = bf(&s, P0, &ARASHIN_WAR_BEAST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[beast], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, bears, beast);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert!(in_gy(&s, P1, &GRIZZLY_BEARS));
    assert_eq!(face_down(&s, P0).len(), 1);
}

#[test]
fn arashin_war_beast_does_nothing_unblocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ARASHIN_WAR_BEAST])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let beast = bf(&s, P0, &ARASHIN_WAR_BEAST);
    let s = hit_unblocked(&s, beast);
    let s = settle(&s);
    assert!(face_down(&s, P0).is_empty());
}

#[test]
fn archers_of_qarsi_is_a_defender_with_reach() {
    let s = Scenario::new().battlefield(P0, &[ARCHERS_OF_QARSI]).build();
    let id = bf(&s, P0, &ARCHERS_OF_QARSI);
    assert!(s.has_keyword(id, Keyword::Defender) && s.has_keyword(id, Keyword::Reach));
    assert_eq!(stats(&s, id), (Some(5), Some(2)));
}

#[test]
fn battlefront_krushok_and_countered_creatures_can_be_blocked_by_only_one() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BATTLEFRONT_KRUSHOK, GRIZZLY_BEARS, BEAR_CUB])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .build();
    let krushok = bf(&s, P0, &BATTLEFRONT_KRUSHOK);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P1, &HILL_GIANT);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = attack(&s, P0, &[krushok, bears, cub], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let double = |attacker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![
                    BlockDeclaration {
                        blocker: giant,
                        attacker,
                    },
                    BlockDeclaration {
                        blocker: angel,
                        attacker,
                    },
                ],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(double(krushok).is_err());
    assert!(double(bears).is_err(), "it has a +1/+1 counter");
    assert!(double(cub).is_ok(), "no counter: two blockers are fine");
}

#[test]
fn destructor_dragon_destroys_a_noncreature_permanent_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[DESTRUCTOR_DRAGON])
        .battlefield(P1, &[FOREST, GRIZZLY_BEARS])
        .hand(P1, &[MURDEROUS_CUT])
        .mana(P1, ManaType::Black, 5)
        .active_player(P1)
        .build();
    let dragon = bf(&s, P0, &DESTRUCTOR_DRAGON);
    let forest = bf(&s, P1, &FOREST);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P1,
        &MURDEROUS_CUT,
        vec![obj(dragon)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bears)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a creature isn't a legal target"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(forest)]));
    assert!(!on_bf(&s, P1, &FOREST));
    assert!(on_bf(&s, P1, &GRIZZLY_BEARS));
}

#[test]
fn feral_krushok_is_a_five_four() {
    let s = Scenario::new().battlefield(P0, &[FERAL_KRUSHOK]).build();
    assert_eq!(stats(&s, bf(&s, P0, &FERAL_KRUSHOK)), (Some(5), Some(4)));
}

#[test]
fn formless_nurturing_manifests_with_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[FORMLESS_NURTURING])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORMLESS_NURTURING,
        vec![],
        Payment::from_pool(),
    ));
    let id = face_down(&s, P0)[0];
    assert_eq!(counters(&s, id), 1);
    assert_eq!(stats(&s, id), (Some(3), Some(3)));
}

#[test]
fn frontier_mastodon_enters_with_a_counter_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[FRONTIER_MASTODON])
            .mana(P0, ManaType::Green, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &FRONTIER_MASTODON,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(
            counters(&s, bf(&s, P0, &FRONTIER_MASTODON)),
            u32::from(ferocious)
        );
    }
}

#[test]
fn frontier_siege_khans_adds_gg_in_each_main_phase() {
    let s = Scenario::new()
        .hand(P0, &[FRONTIER_SIEGE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &FRONTIER_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = to_my_upkeep(&s, 3);
    // Turn 3's precombat main.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn frontier_siege_dragons_lets_a_flyer_fight_when_it_enters() {
    let s = Scenario::new()
        .hand(P0, &[FRONTIER_SIEGE, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 5)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(&s, P0, &FRONTIER_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let s = target_if_asked(&s, P0, vec![obj(giant)]);
    let s = resolve_top(&s);
    let s = if matches!(s.pending, Some(Decision::EffectChoice { .. })) {
        option(&s, P0, 1)
    } else {
        s
    };
    assert!(in_gy(&s, P1, &HILL_GIANT), "4 damage kills the giant");
    assert!(
        on_bf(&s, P0, &SERRA_ANGEL),
        "3 damage doesn't kill the angel"
    );
}

#[test]
fn fruit_of_the_first_tree_gains_and_draws_toughness_when_the_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &FRUIT_OF_THE_FIRST_TREE, P0, &GRIZZLY_BEARS)
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 10)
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
    assert_eq!(life(&s, P0), 22);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert!(in_gy(&s, P0, &FRUIT_OF_THE_FIRST_TREE));
}

#[test]
fn return_to_the_earth_hits_artifacts_enchantments_and_flyers() {
    let s = Scenario::new()
        .hand(P0, &[RETURN_TO_THE_EARTH, RETURN_TO_THE_EARTH])
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &RETURN_TO_THE_EARTH,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RETURN_TO_THE_EARTH,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn ruthless_instincts_modes() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[RUTHLESS_INSTINCTS, RUTHLESS_INSTINCTS])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 6)
        .build();
    let attacker = bf(&s, P0, &GRIZZLY_BEARS);
    let idle = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[attacker], P1);
    // Mode 1 needs an attacker; mode 0 a nonattacker.
    assert!(
        try_cast_mode(&s, attacker, 0).is_err(),
        "an attacking creature isn't a legal first-mode target"
    );
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RUTHLESS_INSTINCTS,
        vec![obj(idle)],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(s.has_keyword(idle, Keyword::Reach) && s.has_keyword(idle, Keyword::Deathtouch));
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &RUTHLESS_INSTINCTS,
        vec![obj(attacker)],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(stats(&s, attacker), (Some(4), Some(4)));
    assert!(s.has_keyword(attacker, Keyword::Trample));
}

fn try_cast_mode(s: &GameState, target: ObjectId, mode: usize) -> Result<GameState, InvalidAction> {
    let card = s.find_in_hand(P0, &RUTHLESS_INSTINCTS).unwrap();
    apply(
        s,
        GameAction::cast(P0, card)
            .targets(vec![obj(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

#[test]
fn shamanic_revelation_draws_per_creature_and_gains_with_ferocious() {
    let s = Scenario::new()
        .hand(P0, &[SHAMANIC_REVELATION])
        .battlefield(P0, &[GRIZZLY_BEARS, ALPINE_GRIZZLY, SERRA_ANGEL])
        .unknown_library(P0, 10)
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHAMANIC_REVELATION,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(life(&s, P0), 28, "two creatures with power 4 or greater");
}

#[test]
fn sudden_reclamation_mills_four_then_returns_a_creature_and_a_land() {
    let s = Scenario::new()
        .hand(P0, &[SUDDEN_RECLAMATION])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .library(P0, &[SHOCK, SHOCK, SHOCK, SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUDDEN_RECLAMATION,
        vec![],
        Payment::from_pool(),
    ));
    let s = if s.pending.is_some() {
        let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    let s = if s.pending.is_some() {
        let forest = s.find_in_graveyard(P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn temur_runemark_gives_plus_two_and_trample_with_a_blue_or_red_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TEMUR_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, BATTERING_CRAGHORN])
        .attached(P0, &TEMUR_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Trample));
}

#[test]
fn temur_sabertooth_returns_another_creature_to_become_indestructible() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMUR_SABERTOOTH, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tooth = bf(&s, P0, &TEMUR_SABERTOOTH);
    let i = ability_index(&s, tooth, "return another creature");
    let s = resolve_top(&activate(&s, P0, tooth, i, vec![], Payment::from_pool()).unwrap());
    let s = option(&s, P0, 1);
    let s = if s.pending.is_some() {
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.has_keyword(tooth, Keyword::Indestructible));
}

#[test]
fn temur_sabertooth_declined_or_alone_gains_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[TEMUR_SABERTOOTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let tooth = bf(&s, P0, &TEMUR_SABERTOOTH);
    let i = ability_index(&s, tooth, "return another creature");
    let s = resolve_top(&activate(&s, P0, tooth, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(tooth, Keyword::Indestructible));
}

#[test]
fn temur_war_shaman_manifests_and_may_fight_when_a_creature_turns_up() {
    let s = Scenario::new()
        .hand(P0, &[TEMUR_WAR_SHAMAN])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TEMUR_WAR_SHAMAN,
        vec![],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    let manifest = face_down(&s, P0)[0];
    // Grizzly Bears turns face up for its mana cost.
    let s = act(
        &s,
        GameAction::turn_face_up(P0, manifest)
            .payment(Payment::from_pool())
            .build(),
    );
    let s = target_if_asked(&s, P0, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(in_gy(&s, P1, &BEAR_CUB));
}

#[test]
fn warden_of_the_first_tree_grows_through_its_forms() {
    let s = Scenario::new()
        .battlefield(P0, &[WARDEN_OF_THE_FIRST_TREE])
        .mana(P0, ManaType::White, 22)
        .build();
    let id = bf(&s, P0, &WARDEN_OF_THE_FIRST_TREE);
    assert_eq!(stats(&s, id), (Some(1), Some(1)));
    let spirit = ability_index(&s, id, "If this creature is a Spirit");
    let warrior = ability_index(&s, id, "If this creature is a Warrior");
    let human = ability_index(&s, id, "becomes a Human Warrior");
    // Out of order: nothing happens.
    let s = resolve_top(&activate(&s, P0, id, spirit, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, id), 0);
    let s = resolve_top(&activate(&s, P0, id, warrior, vec![], Payment::from_pool()).unwrap());
    assert!(!s.has_keyword(id, Keyword::Trample));
    let s = resolve_top(&activate(&s, P0, id, human, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, id), (Some(3), Some(3)));
    let s = resolve_top(&activate(&s, P0, id, warrior, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Trample) && s.has_keyword(id, Keyword::Lifelink));
    assert!(s.characteristics(id).unwrap().has_subtype("Spirit"));
    let s = resolve_top(&activate(&s, P0, id, spirit, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, id), 5);
    assert_eq!(stats(&s, id), (Some(8), Some(8)));
}

#[test]
fn whisperer_of_the_wilds_taps_for_two_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new().battlefield(P0, &[WHISPERER_OF_THE_WILDS]);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let id = bf(&s, P0, &WHISPERER_OF_THE_WILDS);
        let abilities: Vec<usize> = s
            .abilities_of(id)
            .iter()
            .enumerate()
            .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(abilities.len(), 2);
        let s = activate(&s, P0, id, abilities[1], vec![], Payment::default());
        match (ferocious, s) {
            (true, Ok(s)) => assert_eq!(s.player(P0).mana_pool.total(), 2),
            (false, r) => assert!(r.is_err(), "ferocious only"),
            (true, Err(e)) => panic!("{e}"),
        }
    }
}

#[test]
fn whisperwood_elemental_manifests_each_end_step_and_can_sacrifice_for_more() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISPERWOOD_ELEMENTAL, GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND, SHOCK, SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P1, 5)
        .build();
    let me = bf(&s, P0, &WHISPERWOOD_ELEMENTAL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, me, "face-up nontoken creatures");
    let s = resolve_top(&activate(&s, P0, me, i, vec![], Payment::from_pool()).unwrap());
    assert!(in_gy(&s, P0, &WHISPERWOOD_ELEMENTAL));
    // The Bears die: manifest the top card.
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SHOCK,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(face_down(&s, P0).len(), 1);
}

#[test]
fn whisperwood_elemental_end_step_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[WHISPERWOOD_ELEMENTAL])
        .library(P0, &[FOREST, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(face_down(&s, P0).len(), 1);
}

#[test]
fn wildcall_manifests_with_x_counters() {
    let s = Scenario::new()
        .hand(P0, &[WILDCALL])
        .library(P0, &[FOREST, ISLAND])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&cast_x(&s, P0, &WILDCALL, vec![], 3, Payment::from_pool()));
    let id = face_down(&s, P0)[0];
    assert_eq!(counters(&s, id), 3);
    assert_eq!(stats(&s, id), (Some(5), Some(5)));
}

#[test]
fn winds_of_qal_sisma_prevents_combat_damage() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .hand(P0, &[WINDS_OF_QAL_SISMA])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[BEAR_CUB])
            .mana(P0, ManaType::Green, 2);
        if ferocious {
            sc = sc.battlefield(P0, &[ALPINE_GRIZZLY]);
        }
        let s = sc.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[bears], P1);
        let s = resolve_top(&cast(
            &s,
            P0,
            &WINDS_OF_QAL_SISMA,
            vec![],
            Payment::from_pool(),
        ));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        // Ferocious prevents only the opponents' creatures' damage.
        assert_eq!(life(&s, P1), if ferocious { 18 } else { 20 });
    }
}

#[test]
fn yasova_dragonclaw_steals_a_weaker_creature_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[YASOVA_DRAGONCLAW, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(MOUNTAIN.clone()))
        .map(|o| o.id)
        .collect();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = advance_until(&s, |s| s.turn.step == Step::PrecombatMain);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
    });
    // Power 4 isn't less than 4: the angel isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    assert_eq!(s.object(bears).unwrap().controller, P0);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// P0 controls a Hill Giant (3/3) and Savannah Lions (2/1): bolster puts
/// its counters on the Lions, the least toughness.
fn bolster_board() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// The +1/+1 counters on P0's Savannah Lions and Hill Giant.
fn bolstered(s: &GameState) -> (u32, u32) {
    let count = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    (count(&SAVANNAH_LIONS), count(&HILL_GIANT))
}

/// Cached Defenses: "Bolster 3."
#[test]
fn cached_defenses_bolsters_three() {
    let s = bolster_board()
        .hand(P0, &[CACHED_DEFENSES])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &CACHED_DEFENSES,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bolstered(&s), (3, 0));
}

/// Map the Wastes: "Search your library for a basic land card, put it onto
/// the battlefield tapped, then shuffle. Bolster 1."
#[test]
fn map_the_wastes_fetches_a_tapped_land_and_bolsters() {
    let s = bolster_board()
        .hand(P0, &[MAP_THE_WASTES])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let mut s = cast(&s, P0, &MAP_THE_WASTES, vec![], Payment::from_pool());
    s = resolve_top(&s);
    if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        s = choose(&s, P0, vec![forest]);
    }
    let forest = s.find_on_battlefield(P0, &FOREST).expect("a Forest");
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(bolstered(&s), (1, 0));
}

/// Sandsteppe Mastodon: "Reach. When this creature enters, bolster 5."
#[test]
fn sandsteppe_mastodon_bolsters_five() {
    let s = bolster_board()
        .hand(P0, &[SANDSTEPPE_MASTODON])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &SANDSTEPPE_MASTODON,
        vec![],
        Payment::from_pool(),
    ));
    let id = s.find_on_battlefield(P0, &SANDSTEPPE_MASTODON).unwrap();
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(bolstered(&s), (5, 0));
}
