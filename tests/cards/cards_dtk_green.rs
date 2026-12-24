//! Behaviour tests for the green Dragons of Tarkir (DTK) cards: each test casts,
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
fn aerie_bowmasters_has_reach_and_megamorphs() {
    let s = Scenario::new()
        .hand(P0, &[AERIE_BOWMASTERS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let (s, id) = cast_face_down(&s, &AERIE_BOWMASTERS);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(counters(&s, id), 1);
    assert_eq!(stats(&s, id), (Some(4), Some(5)));
}

#[test]
fn ainok_artillerist_has_reach_only_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[AINOK_ARTILLERIST])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &AINOK_ARTILLERIST), Keyword::Reach));
    let s = Scenario::new()
        .battlefield(P0, &[AINOK_ARTILLERIST])
        .counters(P0, &AINOK_ARTILLERIST, CounterKind::PlusOnePlusOne, 1)
        .build();
    let id = bf(&s, P0, &AINOK_ARTILLERIST);
    assert!(s.has_keyword(id, Keyword::Reach));
    assert_eq!(stats(&s, id), (Some(5), Some(2)));
}

#[test]
fn ainok_survivalist_destroys_an_artifact_or_enchantment_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[AINOK_SURVIVALIST])
        .battlefield(P1, &[HARDENED_SCALES, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let scales = bf(&s, P1, &HARDENED_SCALES);
    let (s, id) = cast_face_down(&s, &AINOK_SURVIVALIST);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(scales)]);
    let s = settle(&s);
    assert!(!on_bf(&s, P1, &HARDENED_SCALES));
    assert_eq!(counters(&s, id), 1);
}

#[test]
fn assault_formation_assigns_damage_by_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ASSAULT_FORMATION, ROTTING_MASTODON])
        .build();
    let mastodon = bf(&s, P0, &ROTTING_MASTODON);
    let s = hit_unblocked(&s, mastodon);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 12, "toughness 8 instead of power 2");
}

#[test]
fn assault_formation_lets_a_defender_attack_and_pumps_toughness() {
    let s = Scenario::new()
        .battlefield(P0, &[ASSAULT_FORMATION, ARCHERS_OF_QARSI])
        .mana(P0, ManaType::Green, 4)
        .build();
    let archers = bf(&s, P0, &ARCHERS_OF_QARSI);
    let formation = bf(&s, P0, &ASSAULT_FORMATION);
    let pump = ability_index(&s, formation, "get +0/+1");
    let s = resolve_top(&activate(&s, P0, formation, pump, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, archers), (Some(5), Some(3)));
    let free = ability_index(&s, formation, "as though it didn't have defender");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            formation,
            free,
            vec![obj(archers)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[archers], P1);
    assert!(s.object(archers).unwrap().tapped);
}

#[test]
fn atarka_beastbreaker_pumps_only_when_formidable() {
    for (others, ok) in [
        (vec![SERRA_ANGEL, SERRA_ANGEL], true),
        (vec![SERRA_ANGEL], false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[ATARKA_BEASTBREAKER])
            .battlefield(P0, &others)
            .mana(P0, ManaType::Green, 5)
            .build();
        let id = bf(&s, P0, &ATARKA_BEASTBREAKER);
        let i = ability_index(&s, id, "gets +4/+4");
        let r = activate(&s, P0, id, i, vec![], Payment::from_pool());
        assert_eq!(r.is_ok(), ok);
        if let Ok(s) = r {
            assert_eq!(stats(&resolve_top(&s), id), (Some(6), Some(6)));
        }
    }
}

#[test]
fn avatar_of_the_resolute_counts_other_creatures_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[AVATAR_OF_THE_RESOLUTE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVATAR_OF_THE_RESOLUTE,
        vec![],
        Payment::from_pool(),
    ));
    let id = bf(&s, P0, &AVATAR_OF_THE_RESOLUTE);
    assert_eq!(counters(&s, id), 2, "one per creature, not per counter");
    assert!(s.has_keyword(id, Keyword::Reach) && s.has_keyword(id, Keyword::Trample));
    assert_eq!(stats(&s, id), (Some(5), Some(4)));
}

fn total_power_eight() -> Vec<OracleId> {
    vec![SERRA_ANGEL, SERRA_ANGEL]
}

#[test]
fn circle_of_elders_taps_for_three_colorless_only_when_formidable() {
    for (others, ok) in [(total_power_eight(), true), (vec![SERRA_ANGEL], false)] {
        let s = Scenario::new()
            .battlefield(P0, &[CIRCLE_OF_ELDERS])
            .battlefield(P0, &others)
            .build();
        let id = bf(&s, P0, &CIRCLE_OF_ELDERS);
        assert!(s.has_keyword(id, Keyword::Vigilance));
        let index = s
            .abilities_of(id)
            .iter()
            .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
            .unwrap();
        let r = activate(&s, P0, id, index, vec![], Payment::default());
        assert_eq!(r.is_ok(), ok);
        if let Ok(s) = r {
            assert_eq!(s.player(P0).mana_pool.total(), 3);
        }
    }
}

/// Ruling: each creature card has mana value 3 or less (not the total).
#[test]
fn collected_company_puts_up_to_two_cheap_creatures_onto_the_battlefield() {
    let s = Scenario::new()
        .hand(P0, &[COLLECTED_COMPANY])
        .library(
            P0,
            &[
                GRIZZLY_BEARS,
                SERRA_ANGEL,
                BEAR_CUB,
                HILL_GIANT,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLLECTED_COMPANY,
        vec![],
        Payment::from_pool(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    // Serra Angel (mana value 5) isn't a candidate.
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![bears, cub]);
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS) && on_bf(&s, P0, &BEAR_CUB));
    assert!(!in_gy(&s, P0, &SERRA_ANGEL), "the rest go to the bottom");
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn colossodon_yearling_and_conifer_strider() {
    let s = Scenario::new()
        .battlefield(P0, &[COLOSSODON_YEARLING, CONIFER_STRIDER])
        .build();
    assert_eq!(
        stats(&s, bf(&s, P0, &COLOSSODON_YEARLING)),
        (Some(2), Some(4))
    );
    let strider = bf(&s, P0, &CONIFER_STRIDER);
    assert_eq!(stats(&s, strider), (Some(5), Some(1)));
    assert!(s.has_keyword(strider, Keyword::Hexproof));
}

/// Rulings: it triggers only from the graveyard; you choose face up or face
/// down (or neither) as the ability resolves.
#[test]
fn deathmist_raptor_returns_from_the_graveyard_when_a_permanent_is_turned_up() {
    for mode in [0usize, 1] {
        let s = Scenario::new()
            .hand(P0, &[KIN_TREE_WARDEN])
            .graveyard(P0, &[DEATHMIST_RAPTOR])
            .mana(P0, ManaType::Green, 4)
            .build();
        let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
        let s = turn_up(&s, id);
        let s = settle(&s);
        let s = option(&s, P0, 1);
        let s = if s.pending.is_some() {
            option(&s, P0, mode)
        } else {
            s
        };
        let s = settle(&s);
        let raptor = s
            .permanents()
            .find(|o| o.controller == P0 && (o.face_down == (mode == 1)) && o.id != id)
            .map(|o| o.id)
            .expect("the Raptor returned");
        assert_eq!(s.object(raptor).unwrap().face_down, mode == 1);
        assert!(!in_gy(&s, P0, &DEATHMIST_RAPTOR));
    }
}

#[test]
fn deathmist_raptor_on_the_battlefield_does_not_return_anything() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHMIST_RAPTOR])
        .hand(P0, &[KIN_TREE_WARDEN])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
    let s = turn_up(&s, id);
    assert!(s.stack.is_empty());
}

#[test]
fn deathmist_raptor_stats_and_megamorph() {
    let s = Scenario::new()
        .hand(P0, &[DEATHMIST_RAPTOR])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, id) = cast_face_down(&s, &DEATHMIST_RAPTOR);
    let s = turn_up(&s, id);
    assert_eq!(counters(&s, id), 1);
    assert!(s.has_keyword(id, Keyword::Deathtouch));
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
}

/// Ruling: power is compared only as blockers are declared.
#[test]
fn den_protector_can_not_be_blocked_by_weaker_creatures_and_returns_a_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEN_PROTECTOR])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let protector = bf(&s, P0, &DEN_PROTECTOR);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[protector], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let try_block = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker,
                    attacker: protector,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(elves).is_err(), "power 1 is less than 2");
    assert!(try_block(bears).is_ok());
}

#[test]
fn den_protector_megamorph_returns_a_card_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[DEN_PROTECTOR])
        .graveyard(P0, &[SHOCK])
        .mana(P0, ManaType::Green, 5)
        .build();
    let (s, id) = cast_face_down(&s, &DEN_PROTECTOR);
    let s = turn_up(&s, id);
    let shock = s.find_in_graveyard(P0, &SHOCK).unwrap();
    let s = target_if_asked(&s, P0, vec![obj(shock)]);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(counters(&s, id), 1);
}

#[test]
fn display_of_dominance_destroys_a_blue_or_black_noncreature_permanent() {
    let s = Scenario::new()
        .hand(P0, &[DISPLAY_OF_DOMINANCE])
        .battlefield(
            P1,
            &[QUIET_CONTEMPLATION, HARDENED_SCALES, JESKAI_WINDSCOUT],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let blue = bf(&s, P1, &QUIET_CONTEMPLATION);
    let green = bf(&s, P1, &HARDENED_SCALES);
    let creature = bf(&s, P1, &JESKAI_WINDSCOUT);
    assert!(
        try_cast_mode(&s, &DISPLAY_OF_DOMINANCE, green, 0).is_err(),
        "green"
    );
    assert!(
        try_cast_mode(&s, &DISPLAY_OF_DOMINANCE, creature, 0).is_err(),
        "a creature"
    );
    let s = resolve_top(&try_cast_mode(&s, &DISPLAY_OF_DOMINANCE, blue, 0).unwrap());
    assert!(!on_bf(&s, P1, &QUIET_CONTEMPLATION));
}

fn try_cast_mode(
    s: &GameState,
    card: &OracleId,
    target: ObjectId,
    mode: usize,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(vec![obj(target)])
            .payment(Payment::from_pool())
            .mode(Some(mode))
            .build(),
        &ApplyFlags::NONE,
    )
}

/// Ruling: it affects the rules, not just the permanents there as it resolves.
#[test]
fn display_of_dominance_shields_permanents_from_blue_and_black_spells() {
    let s = Scenario::new()
        .hand(P0, &[DISPLAY_OF_DOMINANCE])
        .hand(P1, &[FORCE_AWAY, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .mana(P1, ManaType::Blue, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let card = s.find_in_hand(P0, &DISPLAY_OF_DOMINANCE).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .mode(Some(1))
            .build(),
    ));
    let mut s = s;
    s.priority = Some(P1);
    assert!(try_cast(&s, P1, &FORCE_AWAY, vec![obj(bears)], Payment::from_pool()).is_err());
    assert!(
        try_cast(&s, P1, &SHOCK, vec![obj(bears)], Payment::from_pool()).is_ok(),
        "red is fine"
    );
}

#[test]
fn dragon_scarred_bear_regenerates_only_when_formidable() {
    for (others, ok) in [
        (vec![SERRA_ANGEL, SERRA_ANGEL], true),
        (vec![GRIZZLY_BEARS], false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[DRAGON_SCARRED_BEAR])
            .battlefield(P0, &others)
            .mana(P0, ManaType::Green, 2)
            .build();
        let id = bf(&s, P0, &DRAGON_SCARRED_BEAR);
        let i = ability_index(&s, id, "Regenerate");
        assert_eq!(
            activate(&s, P0, id, i, vec![], Payment::from_pool()).is_ok(),
            ok
        );
    }
}

#[test]
fn explosive_vegetation_puts_two_basic_lands_tapped() {
    let s = Scenario::new()
        .hand(P0, &[EXPLOSIVE_VEGETATION])
        .library(P0, &[FOREST, ISLAND, SHOCK, FOREST])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPLOSIVE_VEGETATION,
        vec![],
        Payment::from_pool(),
    ));
    let ids: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.oracle_id.as_ref() != Some(&SHOCK))
        .take(2)
        .collect();
    let s = choose(&s, P0, ids);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.types.contains(&CardType::Land))
        .map(|o| o.id)
        .collect();
    assert_eq!(lands.len(), 2);
    assert!(lands.iter().all(|id| s.object(*id).unwrap().tapped));
}

#[test]
fn glade_watcher_attacks_despite_defender_when_formidable() {
    for (others, ok) in [
        (vec![SERRA_ANGEL, SERRA_ANGEL], true),
        (vec![GRIZZLY_BEARS], false),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[GLADE_WATCHER])
            .battlefield(P0, &others)
            .mana(P0, ManaType::Green, 1)
            .build();
        let id = bf(&s, P0, &GLADE_WATCHER);
        assert!(s.has_keyword(id, Keyword::Defender));
        let i = ability_index(&s, id, "didn't have defender");
        assert_eq!(
            activate(&s, P0, id, i, vec![], Payment::from_pool()).is_ok(),
            ok
        );
    }
}

#[test]
fn guardian_shield_bearer_puts_a_counter_on_another_creature() {
    let s = Scenario::new()
        .hand(P0, &[GUARDIAN_SHIELD_BEARER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &GUARDIAN_SHIELD_BEARER);
    let s = turn_up(&s, id);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(id)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "another creature"
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, id), 1);
}

#[test]
fn herdchaser_dragon_grows_the_other_dragons() {
    let s = Scenario::new()
        .hand(P0, &[HERDCHASER_DRAGON])
        .battlefield(P0, &[NOXIOUS_DRAGON, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 10)
        .build();
    let dragon = bf(&s, P0, &NOXIOUS_DRAGON);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &HERDCHASER_DRAGON);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(counters(&s, dragon), 1);
    assert_eq!(counters(&s, bears), 0);
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
    assert!(s.has_keyword(id, Keyword::Flying) && s.has_keyword(id, Keyword::Trample));
}

#[test]
fn lurking_arynx_forces_a_block_when_formidable() {
    let s = Scenario::new()
        .battlefield(P0, &[LURKING_ARYNX, SERRA_ANGEL, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let arynx = bf(&s, P0, &LURKING_ARYNX);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let i = ability_index(&s, arynx, "blocks this creature");
    let s =
        resolve_top(&activate(&s, P0, arynx, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&bears))
    );
    let poor = Scenario::new()
        .battlefield(P0, &[LURKING_ARYNX])
        .mana(P0, ManaType::Green, 3)
        .build();
    let arynx = bf(&poor, P0, &LURKING_ARYNX);
    assert!(activate(&poor, P0, arynx, i, vec![obj(arynx)], Payment::from_pool()).is_err());
}

/// Ruling: with only one legal target left, that one still gets the bonus.
#[test]
fn press_the_advantage_pumps_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[PRESS_THE_ADVANTAGE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Green, 4)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRESS_THE_ADVANTAGE,
        vec![obj(a), obj(b)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, a), (Some(4), Some(4)));
    assert_eq!(stats(&s, b), (Some(4), Some(4)));
    assert!(s.has_keyword(a, Keyword::Trample) && s.has_keyword(b, Keyword::Trample));
}

#[test]
fn press_the_advantage_with_one_target() {
    let s = Scenario::new()
        .hand(P0, &[PRESS_THE_ADVANTAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRESS_THE_ADVANTAGE,
        vec![obj(a)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, a), (Some(4), Some(4)));
}

/// Ruling: it can be cast with no face-down creatures; the prevention still
/// applies.
#[test]
fn revealing_wind_prevents_all_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[REVEALING_WIND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&cast(&s, P0, &REVEALING_WIND, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(life(&s, P1), 20);
}

/// Ruling: the face-down permanent must be a creature (here it is).
#[test]
fn salt_road_ambushers_puts_two_counters_on_another_creature_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[KIN_TREE_WARDEN])
        .battlefield(P0, &[SALT_ROAD_AMBUSHERS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let (s, id) = cast_face_down(&s, &KIN_TREE_WARDEN);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(counters(&s, id), 2);
}

#[test]
fn salt_road_ambushers_does_not_trigger_for_itself() {
    let s = Scenario::new()
        .hand(P0, &[SALT_ROAD_AMBUSHERS])
        .mana(P0, ManaType::Green, 8)
        .build();
    let (s, id) = cast_face_down(&s, &SALT_ROAD_AMBUSHERS);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(counters(&s, id), 1, "only its megamorph counter");
}

#[test]
fn salt_road_quartermasters_moves_its_counters() {
    let s = Scenario::new()
        .hand(P0, &[SALT_ROAD_QUARTERMASTERS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SALT_ROAD_QUARTERMASTERS,
        vec![],
        Payment::from_pool(),
    ));
    let me = bf(&s, P0, &SALT_ROAD_QUARTERMASTERS);
    assert_eq!(counters(&s, me), 2);
    let i = ability_index(&s, me, "Remove a +1/+1 counter");
    let payment = Payment {
        additional: vec![AdditionalCost::RemoveCountersOfKind(vec![(
            me,
            CounterKind::PlusOnePlusOne,
            1,
        )])],
        ..Payment::from_pool()
    };
    let s = resolve_top(&activate(&s, P0, me, i, vec![obj(bears)], payment).unwrap());
    assert_eq!((counters(&s, me), counters(&s, bears)), (1, 1));
}

/// Rulings: revealing a Dragon card or controlling a Dragon each give the
/// counter, but not twice.
#[test]
fn scaleguard_sentinels_enter_with_a_counter_with_a_dragon() {
    let build = |reveal: bool, control: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[SCALEGUARD_SENTINELS])
            .mana(P0, ManaType::Green, 2);
        if reveal {
            sc = sc.hand(P0, &[NOXIOUS_DRAGON]);
        }
        if control {
            sc = sc.battlefield(P0, &[NOXIOUS_DRAGON]);
        }
        sc.build()
    };
    for (reveal, control, expected) in [
        (false, false, 0),
        (true, false, 1),
        (false, true, 1),
        (true, true, 1),
    ] {
        let s = build(reveal, control);
        let additional = if reveal {
            let dragon = s.find_in_hand(P0, &NOXIOUS_DRAGON).unwrap();
            vec![AdditionalCost::OptionalCost, AdditionalCost::Reveal(dragon)]
        } else {
            vec![]
        };
        let s = resolve_top(&cast(
            &s,
            P0,
            &SCALEGUARD_SENTINELS,
            vec![],
            Payment {
                additional,
                ..Payment::from_pool()
            },
        ));
        assert_eq!(
            counters(&s, bf(&s, P0, &SCALEGUARD_SENTINELS)),
            expected,
            "{reveal} {control}"
        );
    }
}

#[test]
fn segmented_krotiq_megamorphs_into_a_seven_six() {
    let s = Scenario::new()
        .hand(P0, &[SEGMENTED_KROTIQ])
        .mana(P0, ManaType::Green, 10)
        .build();
    let (s, id) = cast_face_down(&s, &SEGMENTED_KROTIQ);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(7), Some(6)));
}

#[test]
fn servant_of_the_scale_passes_its_counters_on_when_it_dies() {
    let s = Scenario::new()
        .hand(P0, &[SERVANT_OF_THE_SCALE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Green, 1)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SERVANT_OF_THE_SCALE,
        vec![],
        Payment::from_pool(),
    ));
    let servant = bf(&s, P0, &SERVANT_OF_THE_SCALE);
    assert_eq!(stats(&s, servant), (Some(1), Some(1)));
    let mut s = s;
    s.priority = Some(P1);
    let s = cast(&s, P1, &SHOCK, vec![obj(servant)], Payment::from_pool());
    let s = settle(&s);
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 1);
}

#[test]
fn shaman_of_forgotten_ways_mana_pays_only_for_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMAN_OF_FORGOTTEN_WAYS])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK])
        .build();
    let shaman = bf(&s, P0, &SHAMAN_OF_FORGOTTEN_WAYS);
    let index = s
        .abilities_of(shaman)
        .iter()
        .position(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
        .unwrap();
    let s = apply(
        &s,
        GameAction::activate(P0, shaman, index)
            .payment(Payment {
                additional: vec![AdditionalCost::ManaCombination {
                    source: shaman,
                    ability: index,
                    mana: vec![ManaType::Red, ManaType::Red],
                }],
                ..Payment::default()
            })
            .build(),
        &ApplyFlags::NONE,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    // Two mana of any colors cast Grizzly Bears but not Shock.
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ruling: each player's life total becomes the number of creatures they control.
#[test]
fn shaman_of_forgotten_ways_formidable_sets_life_totals() {
    let s = Scenario::new()
        .battlefield(P0, &[SHAMAN_OF_FORGOTTEN_WAYS, SERRA_ANGEL, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 11)
        .build();
    let shaman = bf(&s, P0, &SHAMAN_OF_FORGOTTEN_WAYS);
    let i = ability_index(&s, shaman, "life total becomes");
    let s = resolve_top(&activate(&s, P0, shaman, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((life(&s, P0), life(&s, P1)), (3, 1));
}

#[test]
fn shape_the_sands_gives_plus_five_toughness_and_reach() {
    let s = Scenario::new()
        .hand(P0, &[SHAPE_THE_SANDS])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHAPE_THE_SANDS,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(2), Some(7)));
    assert!(s.has_keyword(bears, Keyword::Reach));
}

#[test]
fn sheltered_aerie_makes_a_land_tap_for_two_mana_of_one_color() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .attached(P0, &SHELTERED_AERIE, P0, &FOREST)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let abilities: Vec<usize> = s
        .abilities_of(forest)
        .iter()
        .enumerate()
        .filter(|(_, a)| matches!(a, Ability::Activated(x) if x.mana_ability))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(abilities.len(), 2, "its own and the granted one");
    let s = activate_for_mana(
        &s,
        P0,
        forest,
        abilities[1],
        Payment::default(),
        ManaType::Blue,
    )
    .unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
}

#[test]
fn sight_of_the_scalelords_buffs_big_creatures_at_the_beginning_of_combat() {
    let s = Scenario::new()
        .battlefield(P0, &[SIGHT_OF_THE_SCALELORDS, SERRA_ANGEL, GRIZZLY_BEARS])
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::BeginningOfCombat && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    assert_eq!(stats(&s, angel), (Some(6), Some(6)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
}

#[test]
fn stampeding_elk_herd_gives_trample_when_formidable() {
    for (others, trample) in [(vec![SERRA_ANGEL], true), (vec![GRIZZLY_BEARS], false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[STAMPEDING_ELK_HERD])
            .battlefield(P0, &others)
            .build();
        let herd = bf(&s, P0, &STAMPEDING_ELK_HERD);
        let other = bf(&s, P0, &others[0]);
        let s = attack(&s, P0, &[herd], P1);
        let s = settle(&s);
        assert_eq!(s.has_keyword(other, Keyword::Trample), trample);
    }
}

#[test]
fn tread_upon_gives_plus_two_and_trample() {
    let s = Scenario::new()
        .hand(P0, &[TREAD_UPON])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &TREAD_UPON,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert!(s.has_keyword(bears, Keyword::Trample));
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

/// Dromoka's Gift: "Bolster 4."
#[test]
fn dromokas_gift_bolsters_four() {
    let s = bolster_board()
        .hand(P0, &[DROMOKAS_GIFT])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle_all(&cast(&s, P0, &DROMOKAS_GIFT, vec![], Payment::from_pool()));
    assert_eq!(bolstered(&s), (4, 0));
}

/// Pinion Feast: "Destroy target creature with flying. Bolster 2."
#[test]
fn pinion_feast_destroys_a_flier_and_bolsters() {
    let s = bolster_board()
        .battlefield(P1, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .hand(P0, &[PINION_FEAST])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &PINION_FEAST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = settle_all(&cast(
        &s,
        P0,
        &PINION_FEAST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert_eq!(bolstered(&s), (2, 0));
}

/// Sandsteppe Scavenger: "When this creature enters, bolster 2."
#[test]
fn sandsteppe_scavenger_bolsters_two() {
    let s = bolster_board()
        .hand(P0, &[SANDSTEPPE_SCAVENGER])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &SANDSTEPPE_SCAVENGER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bolstered(&s), (2, 0));
}

/// Sunbringer's Touch: "Bolster X, where X is the number of cards in your
/// hand. Each creature you control with a +1/+1 counter on it gains trample
/// until end of turn."
#[test]
fn sunbringers_touch_bolsters_by_hand_size_and_gives_trample() {
    let s = bolster_board()
        .hand(P0, &[SUNBRINGERS_TOUCH, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = settle_all(&cast(
        &s,
        P0,
        &SUNBRINGERS_TOUCH,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(bolstered(&s), (3, 0));
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(lions, Keyword::Trample));
    assert!(!s.has_keyword(giant, Keyword::Trample));
}

/// Rules 701.14a, 603.7a: it fights as it enters; the creature that fought
/// gets two +1/+1 counters at the beginning of the next end step.
#[test]
fn foe_razer_regent_fights_and_grows_at_end_of_turn() {
    let s = Scenario::new()
        .hand(P0, &[FOE_RAZER_REGENT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 7)
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let id = s.find_in_hand(P0, &FOE_RAZER_REGENT).unwrap();
    let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap());
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let mut s = s;
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    let regent = s.find_on_battlefield(P0, &FOE_RAZER_REGENT).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::Cleanup || s.turn.number == 2);
    assert_eq!(
        s.object(regent)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
}

/// Rules 708.2a-b, 613.7f: {1}{G}: it becomes a 2/2 face-down creature;
/// face-down creature spells cost {1} less.
#[test]
fn obscuring_aether_turns_itself_face_down() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSCURING_AETHER, FOREST, FOREST])
        .build();
    let aether = s.find_on_battlefield(P0, &OBSCURING_AETHER).unwrap();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let index = ability_index(&s, aether, "face down");
    let s = resolve_top(&activate(&s, P0, aether, index, vec![], Payment::tap(&forests)).unwrap());
    assert!(s.object(aether).unwrap().face_down);
    assert_eq!((s.power(aether), s.toughness(aether)), (Some(2), Some(2)));
}
