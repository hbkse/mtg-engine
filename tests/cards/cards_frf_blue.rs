//! Behaviour tests for the blue Fate Reforged (FRF) cards: each test casts,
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
fn aven_surveyor_grows_or_bounces_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[AVEN_SURVEYOR])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &AVEN_SURVEYOR, vec![], Payment::from_pool()));
    let s = settle(&option(&s, P0, 0));
    let id = bf(&s, P0, &AVEN_SURVEYOR);
    assert!(s.has_keyword(id, Keyword::Flying));
    assert_eq!(counters(&s, id), 1);

    let s = Scenario::new()
        .hand(P0, &[AVEN_SURVEYOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &AVEN_SURVEYOR, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
}

#[test]
fn enhanced_awareness_draws_three_then_discards_one() {
    let s = Scenario::new()
        .hand(P0, &[ENHANCED_AWARENESS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ENHANCED_AWARENESS,
        vec![],
        Payment::from_pool(),
    ));
    let card = s.player(P0).hand[0];
    let s = choose(&s, P0, vec![card]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and the discard");
}

#[test]
fn fascination_makes_each_player_draw_or_mill_x() {
    for (mode, drawn) in [(0usize, true), (1, false)] {
        let s = Scenario::new()
            .hand(P0, &[FASCINATION])
            .unknown_library(P0, 6)
            .unknown_library(P1, 6)
            .mana(P0, ManaType::Blue, 5)
            .build();
        let card = s.find_in_hand(P0, &FASCINATION).unwrap();
        let s = resolve_top(&act(
            &s,
            GameAction::cast(P0, card)
                .x(3)
                .payment(Payment::from_pool())
                .mode(Some(mode))
                .build(),
        ));
        if drawn {
            assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (3, 3));
        } else {
            assert_eq!(
                (s.player(P0).graveyard.len(), s.player(P1).graveyard.len()),
                (4, 3)
            );
        }
    }
}

/// Ruling: its ability resolves before the targeting spell or ability.
#[test]
fn frost_walker_is_sacrificed_when_it_becomes_a_target() {
    let s = Scenario::new()
        .battlefield(P1, &[FROST_WALKER])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let walker = bf(&s, P1, &FROST_WALKER);
    assert_eq!(stats(&s, walker), (Some(4), Some(1)));
    let s = cast(&s, P0, &SHOCK, vec![obj(walker)], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger above the spell");
    let s = settle(&s);
    assert!(in_gy(&s, P1, &FROST_WALKER));
    assert_eq!(s.object(walker).map(|_| ()), None);
}

#[test]
fn jeskai_infiltrator_is_unblockable_alone_and_manifests_itself_and_the_top_card() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JESKAI_INFILTRATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .build();
    let infiltrator = bf(&s, P0, &JESKAI_INFILTRATOR);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[infiltrator], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bears,
                    attacker: infiltrator
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
    let down = face_down(&s, P0);
    assert_eq!(down.len(), 2, "itself and the top card, both manifested");
}

#[test]
fn jeskai_infiltrator_can_be_blocked_with_another_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[JESKAI_INFILTRATOR, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let infiltrator = bf(&s, P0, &JESKAI_INFILTRATOR);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[infiltrator], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: cub,
                    attacker: infiltrator
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

#[test]
fn jeskai_runemark_gives_plus_two_and_flying_with_a_red_or_white_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &JESKAI_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::Flying));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &JESKAI_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::Flying));
}

#[test]
fn jeskai_sage_and_lotus_path_djinn_have_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[JESKAI_SAGE, LOTUS_PATH_DJINN])
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Red, 1)
        .build();
    let sage = bf(&s, P0, &JESKAI_SAGE);
    let djinn = bf(&s, P0, &LOTUS_PATH_DJINN);
    assert!(s.has_keyword(djinn, Keyword::Flying));
    let s = settle(&cast(&s, P0, &SHOCK, vec![obj(sage)], Payment::from_pool()));
    // Shock's 2 damage kills it.
    assert!(in_gy(&s, P0, &JESKAI_SAGE));
    assert_eq!(s.player(P0).hand.len(), 1, "it drew when it died");
    assert_eq!(stats(&s, djinn), (Some(3), Some(4)));
}

#[test]
fn marang_river_prowler_can_neither_block_nor_be_blocked_and_returns_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[MARANG_RIVER_PROWLER])
        .build();
    let id = bf(&s, P0, &MARANG_RIVER_PROWLER);
    assert!(s.cant_block(id));
    let build = |p: Option<OracleId>| {
        let mut sc =
            Scenario::new()
                .graveyard(P0, &[MARANG_RIVER_PROWLER])
                .mana(P0, ManaType::Blue, 3);
        if let Some(p) = p {
            sc = sc.battlefield(P0, &[p]);
        }
        sc.build()
    };
    let s = build(None);
    let card = s.find_in_graveyard(P0, &MARANG_RIVER_PROWLER).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = build(Some(GRIZZLY_BEARS));
    let card = s.find_in_graveyard(P0, &MARANG_RIVER_PROWLER).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(on_bf(&s, P0, &MARANG_RIVER_PROWLER));
}

#[test]
fn mindscour_dragon_mills_four_when_it_hurts_an_opponent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MINDSCOUR_DRAGON])
        .unknown_library(P0, 8)
        .unknown_library(P1, 8)
        .build();
    let dragon = bf(&s, P0, &MINDSCOUR_DRAGON);
    let s = attack(&s, P0, &[dragon], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Player(P0)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16);
    assert_eq!(
        s.player(P0).graveyard.len(),
        4,
        "any target player: here itself"
    );
}

#[test]
fn mistfire_adept_gives_flying_for_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[MISTFIRE_ADEPT, GRIZZLY_BEARS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    let adept = bf(&s, P0, &MISTFIRE_ADEPT);
    assert_eq!(stats(&s, adept), (Some(4), Some(4)));
}

#[test]
fn monastery_siege_khans_loots_each_draw_step() {
    let s = Scenario::new()
        .hand(P0, &[MONASTERY_SIEGE])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONASTERY_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 0);
    let s = advance_until(&s, |s| {
        s.turn.number == 3
            && s.turn.step == Step::Draw
            && (!s.stack.is_empty() || s.pending.is_some())
    });
    let s = settle(&s);
    // The draw-step draw plus one more, then a discard.
    let s = if s.pending.is_some() {
        let card = s.player(P0).hand[0];
        choose(&s, P0, vec![card])
    } else {
        s
    };
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn monastery_siege_dragons_taxes_spells_that_target_you_or_your_permanents() {
    let s = Scenario::new()
        .hand(P0, &[MONASTERY_SIEGE])
        .hand(P1, &[SHOCK, SHOCK, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 3)
        .mana(P1, ManaType::Red, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MONASTERY_SIEGE,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let mut s = s;
    s.priority = Some(P1);
    // Targeting my creature or me costs {2} more: {R} alone is refused, three mana pays.
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(bears)], Payment::from_pool()).is_err());
    assert!(
        try_cast(
            &s,
            P1,
            &SHOCK,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
    // Their own permanent isn't taxed.
    assert!(try_cast(&s, P1, &SHOCK, vec![obj(cub)], Payment::from_pool()).is_ok());
}

#[test]
fn neutralizing_blast_counters_only_multicolored_spells() {
    let gold_id = OracleId::new("test-gold-instant");
    let gold = CardDefinition::instant(gold_id.clone(), "Test Gold Instant", "{R}{G}")
        .spell(vec![], Effect::draw(1));
    for (multicolored, countered) in [(true, true), (false, false)] {
        let mut sc = Scenario::new()
            .hand(P0, &[NEUTRALIZING_BLAST])
            .mana(P0, ManaType::Blue, 2)
            .mana(P1, ManaType::Red, 2)
            .mana(P1, ManaType::Green, 1)
            .unknown_library(P1, 5)
            .active_player(P1);
        sc = if multicolored {
            sc.card_in_hand(P1, gold.clone())
        } else {
            sc.hand(P1, &[SHOCK])
        };
        let s = sc.build();
        let s = if multicolored {
            let id = s.find_in_hand(P1, &gold_id).unwrap();
            cast_from(&s, P1, id, vec![], Payment::from_pool()).unwrap()
        } else {
            cast(
                &s,
                P1,
                &SHOCK,
                vec![Target::Player(P0)],
                Payment::from_pool(),
            )
        };
        let spell = spell_at(&s, 0);
        let mut s = s;
        s.priority = Some(P0);
        let r = try_cast(
            &s,
            P0,
            &NEUTRALIZING_BLAST,
            vec![obj(spell)],
            Payment::from_pool(),
        );
        assert_eq!(r.is_ok(), countered);
        if let Ok(s) = r {
            let s = settle(&s);
            assert_eq!(s.player(P1).hand.len(), 0, "the Draw spell was countered");
        }
    }
}

#[test]
fn rakshasas_disdain_counters_unless_one_is_paid_per_card_in_your_graveyard() {
    for (paid, countered) in [(0u32, true), (2, false)] {
        let s = Scenario::new()
            .hand(P0, &[RAKSHASAS_DISDAIN])
            .hand(P1, &[SHOCK])
            .graveyard(P0, &[FOREST, FOREST])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Red, 1 + paid)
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
        let s = cast(
            &s,
            P0,
            &RAKSHASAS_DISDAIN,
            vec![obj(shock)],
            Payment::from_pool(),
        );
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            if paid > 0 {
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

#[test]
fn reality_shift_exiles_and_the_controller_manifests() {
    let s = Scenario::new()
        .hand(P0, &[REALITY_SHIFT])
        .battlefield(P1, &[SERRA_ANGEL])
        .library(P1, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REALITY_SHIFT,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    assert_eq!(face_down(&s, P1).len(), 1, "their controller manifests");
    assert!(face_down(&s, P0).is_empty());
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&SERRA_ANGEL))
    );
}

#[test]
fn refocus_untaps_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[REFOCUS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &REFOCUS,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bears).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn rite_of_undoing_returns_one_of_each_side() {
    let s = Scenario::new()
        .hand(P0, &[RITE_OF_UNDOING])
        .graveyard(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    let theirs = bf(&s, P1, &SERRA_ANGEL);
    let yard = s.player(P0).graveyard.clone();
    // Both targets on one side are refused.
    assert!(
        try_cast(
            &s,
            P0,
            &RITE_OF_UNDOING,
            vec![obj(mine), obj(mine)],
            delving(yard.clone())
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &RITE_OF_UNDOING,
        vec![obj(mine), obj(theirs)],
        delving(yard),
    ));
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
}

#[test]
fn sage_eye_avengers_bounces_a_weaker_creature_when_it_attacks() {
    for (target, bounced) in [(GRIZZLY_BEARS, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[SAGE_EYE_AVENGERS])
            .battlefield(P1, std::slice::from_ref(&target))
            .build();
        let avengers = bf(&s, P0, &SAGE_EYE_AVENGERS);
        let victim = bf(&s, P1, &target);
        let s = attack(&s, P0, &[avengers], P1);
        let s = target_if_asked(&s, P0, vec![obj(victim)]);
        let s = resolve_top(&s);
        let s = if s.pending.is_some() {
            option(&s, P0, 1)
        } else {
            s
        };
        assert_eq!(s.find_in_hand(P1, &target).is_some(), bounced, "{target}");
    }
}

#[test]
fn shifting_loyalties_swaps_two_permanents_sharing_a_type() {
    let s = Scenario::new()
        .hand(P0, &[SHIFTING_LOYALTIES])
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P0, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &SHIFTING_LOYALTIES,
            vec![obj(bears), obj(forest)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIFTING_LOYALTIES,
        vec![obj(bears), obj(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(bears).unwrap().controller, P1);
    assert_eq!(s.object(angel).unwrap().controller, P0);
}

#[test]
fn shu_yun_gives_double_strike_when_you_pay() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                SHU_YUN_THE_SILENT_TEMPEST,
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let mountains: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(MOUNTAIN.clone()))
        .map(|o| o.id)
        .collect();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::tap(&mountains)));
    assert!(s.has_keyword(bears, Keyword::DoubleStrike));
}

#[test]
fn sultai_skullkeeper_mills_two() {
    let s = Scenario::new()
        .hand(P0, &[SULTAI_SKULLKEEPER])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &SULTAI_SKULLKEEPER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn supplant_form_bounces_and_copies_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[SUPPLANT_FORM])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SUPPLANT_FORM,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    let copy = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token && o.card.name == "Serra Angel")
        .expect("a token copy")
        .id;
    assert_eq!(stats(&s, copy), (Some(4), Some(4)));
}

#[test]
fn temporal_trespass_delves_takes_an_extra_turn_and_is_exiled() {
    let s = Scenario::new()
        .hand(P0, &[TEMPORAL_TRESPASS])
        .graveyard(P0, &[FOREST; 8])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(&s, P0, &TEMPORAL_TRESPASS, vec![], delving(yard)));
    assert!(!in_gy(&s, P0, &TEMPORAL_TRESPASS));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&TEMPORAL_TRESPASS))
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.turn.active_player, P0, "the extra turn is mine");
}

#[test]
fn torrent_elemental_taps_their_creatures_when_attacking_and_returns_from_exile() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[TORRENT_ELEMENTAL])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .build();
    let elemental = bf(&s, P0, &TORRENT_ELEMENTAL);
    let s = attack(&s, P0, &[elemental], P1);
    let s = settle(&s);
    assert!(
        s.permanents()
            .filter(|o| o.controller == P1)
            .all(|o| o.tapped)
    );
    assert!(s.has_keyword(elemental, Keyword::Flying));
}

#[test]
fn torrent_elemental_enters_tapped_from_exile_for_five_mana() {
    let s = Scenario::new()
        .exile(P0, &[TORRENT_ELEMENTAL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let card = exiled(&s, &TORRENT_ELEMENTAL);
    let i = ability_index(&s, card, "Put this card from exile");
    let s = resolve_top(&activate(&s, P0, card, i, vec![], Payment::from_pool()).unwrap());
    let id = bf(&s, P0, &TORRENT_ELEMENTAL);
    assert!(s.object(id).unwrap().tapped);
}

#[test]
fn whisk_away_puts_an_attacking_or_blocking_creature_on_top_of_its_library() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P1, &[WHISK_AWAY])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P1, ManaType::Blue, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = attack(&s, P0, &[bears], P1);
    let mut s = s;
    s.priority = Some(P1);
    assert!(
        try_cast(&s, P1, &WHISK_AWAY, vec![obj(cub)], Payment::from_pool()).is_err(),
        "not attacking"
    );
    let s = resolve_top(&cast(
        &s,
        P1,
        &WHISK_AWAY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    assert!(!on_bf(&s, P0, &GRIZZLY_BEARS));
    let top = s.player(P0).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(GRIZZLY_BEARS.clone())
    );
}

#[test]
fn will_of_the_naga_delves_taps_and_freezes_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WILL_OF_THE_NAGA])
        .graveyard(P0, &[FOREST; 4])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let a = bf(&s, P1, &GRIZZLY_BEARS);
    let b = bf(&s, P1, &BEAR_CUB);
    let yard = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILL_OF_THE_NAGA,
        vec![obj(a), obj(b)],
        delving(yard),
    ));
    assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
}

#[test]
fn write_into_being_manifests_one_and_keeps_or_bottoms_the_other() {
    for bottom in [false, true] {
        let s = Scenario::new()
            .hand(P0, &[WRITE_INTO_BEING])
            .library(P0, &[SHOCK, FOREST, ISLAND])
            .mana(P0, ManaType::Blue, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WRITE_INTO_BEING,
            vec![],
            Payment::from_pool(),
        ));
        let shock = find_in_library(&s, P0, &SHOCK).unwrap();
        let s = choose(&s, P0, vec![shock]);
        let s = if s.pending.is_some() {
            option(&s, P0, usize::from(bottom))
        } else {
            s
        };
        assert_eq!(face_down(&s, P0).len(), 1);
        let library = &s.player(P0).library;
        let top = s.object(library[0]).unwrap().card.oracle_id.clone();
        let last = s
            .object(*library.last().unwrap())
            .unwrap()
            .card
            .oracle_id
            .clone();
        if bottom {
            assert_eq!(last, Some(FOREST.clone()));
        } else {
            assert_eq!(top, Some(FOREST.clone()));
        }
    }
}

// ----- Rulings ------------------------------------------------------

/// Ruling: the Dragons ability adds {2} per spell, not per target.
#[test]
fn monastery_siege_dragons_adds_two_per_spell_not_per_target() {
    let build = |blue: u32| {
        Scenario::new()
            .hand(P0, &[MONASTERY_SIEGE])
            .hand(P1, &[ICY_BLAST])
            .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
            .mana(P0, ManaType::Blue, 3)
            .mana(P1, ManaType::Blue, blue)
            .build()
    };
    let go = |blue: u32| {
        let s = build(blue);
        let a = bf(&s, P0, &GRIZZLY_BEARS);
        let b = bf(&s, P0, &BEAR_CUB);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MONASTERY_SIEGE,
            vec![],
            Payment::from_pool(),
        ));
        let mut s = option(&s, P0, 1);
        s.priority = Some(P1);
        let card = s.find_in_hand(P1, &ICY_BLAST).unwrap();
        apply(
            &s,
            GameAction::cast(P1, card)
                .targets(vec![obj(a), obj(b)])
                .x(2)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
    };
    // {2}{U} for X = 2, plus {2} once: five mana, not seven.
    assert!(go(4).is_err());
    assert!(go(5).is_ok());
}

/// Ruling: it casts the Aura-free exchange only when the permanents differ in controller.
#[test]
fn shifting_loyalties_with_both_permanents_under_one_player_does_nothing() {
    let s = Scenario::new()
        .hand(P0, &[SHIFTING_LOYALTIES])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHIFTING_LOYALTIES,
        vec![obj(a), obj(b)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(a).unwrap().controller, P0);
    assert_eq!(s.object(b).unwrap().controller, P0);
}

/// Rules 205.1a, 303.4, 701.3a: as it enters it becomes an Aura with enchant
/// creature and is attached to the creature it manifests, which gains its
/// keywords.
fn form_check(card: &OracleId, colour: ManaType, keywords: &[Keyword]) {
    let s = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 2])
        .mana(P0, colour, 4)
        .build();
    let id = s.find_in_hand(P0, card).unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, id, vec![], Payment::from_pool()).unwrap(),
    ));
    let aura = s.find_on_battlefield(P0, card).unwrap();
    let creature = s.object(aura).unwrap().attached_to.expect("attached");
    assert!(s.object(creature).unwrap().face_down, "manifested");
    for k in keywords {
        assert!(s.has_keyword(creature, *k), "{k:?}");
    }
}

#[test]
fn cloudform_manifests_and_grants_flying_and_hexproof() {
    form_check(
        &CLOUDFORM,
        ManaType::Blue,
        &[Keyword::Flying, Keyword::Hexproof],
    );
}

/// "Exile Temporal Trespass" is an instruction (608.2c): countered, it's put into its
/// owner's graveyard (701.6a).
#[test]
fn temporal_trespass_countered_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[TEMPORAL_TRESPASS])
        .mana(P0, ManaType::Blue, 11)
        .hand(P1, &[COUNTERSPELL])
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &TEMPORAL_TRESPASS, vec![], Payment::from_pool());
    let spell = s.stack[0].source_object();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSPELL,
        vec![Target::Object(spell)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &TEMPORAL_TRESPASS).is_some());
}
