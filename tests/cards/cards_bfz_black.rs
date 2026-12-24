//! Behaviour tests for the black Battle for Zendikar (BFZ) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Culling Drone: devoid (colorless), ingest.
#[test]
fn culling_drone_is_colorless_and_ingests() {
    let mut s = Scenario::new()
        .battlefield(P0, &[CULLING_DRONE])
        .unknown_library(P1, 3)
        .build();
    let id = s.find_on_battlefield(P0, &CULLING_DRONE).unwrap();
    assert!(s.characteristics(id).unwrap().colors.is_empty());
    s.object_mut(id).unwrap().summoning_sick = false;
    let s = resolve_top(&hit_unblocked(&s, id));
    assert_eq!(s.player(P1).library.len(), 2);
}

/// Dominator Drone: entering with another colorless creature, each
/// opponent loses 2 life; alone (itself doesn't count), nothing.
#[test]
fn dominator_drone_drains_with_another_colorless_creature() {
    let enter = |board: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[DOMINATOR_DRONE])
            .battlefield(P0, board)
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &DOMINATOR_DRONE,
            vec![],
            Payment::from_pool(),
        ));
        if s.stack.is_empty() {
            s
        } else {
            resolve_top(&s)
        }
    };
    assert_eq!(enter(&[CULLING_DRONE]).player(P1).life, 18);
    assert_eq!(enter(&[GRIZZLY_BEARS]).player(P1).life, 20);
    assert_eq!(enter(&[]).player(P1).life, 20);
}

/// Sludge Crawler: {2}: +1/+1 until end of turn.
#[test]
fn sludge_crawler_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[SLUDGE_CRAWLER])
        .mana(P0, ManaType::Black, 2)
        .build();
    let id = s.find_on_battlefield(P0, &SLUDGE_CRAWLER).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::activate(P0, id, 2)
            .payment(Payment::from_pool())
            .build(),
    ));
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
}

/// The payment for a spell cast for its awaken cost (its printed
/// alternative cost, rule 702.113a), from the mana pool.
fn awaken_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// The land is a 0/0 Elemental creature land with haste and `n` +1/+1
/// counters (rule 702.113a).
fn assert_awakened(s: &GameState, land: ObjectId, n: i32) {
    let c = s.characteristics(land).unwrap();
    assert!(c.is_land() && c.is_creature(), "an awakened land");
    assert!(c.subtypes.iter().any(|t| t == "Elemental"));
    assert!(s.has_keyword(land, Keyword::Haste));
    assert_eq!((s.power(land), s.toughness(land)), (Some(n), Some(n)));
}

/// Casts `card` from P0's hand for its awaken cost with these targets (the
/// land last) and resolves it.
fn cast_awakened(s: &GameState, card: &OracleId, targets: Vec<Target>) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    resolve_top(&act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(awaken_cost())
            .build(),
    ))
}

/// Mire's Malice: target opponent discards two cards.
#[test]
fn mires_malice_makes_them_discard() {
    let s = Scenario::new()
        .hand(P0, &[MIRES_MALICE])
        .hand(P1, &[GRIZZLY_BEARS, OPT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MIRES_MALICE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).hand.len(), 0);
}

/// Rising Miasma: all creatures get -2/-2; the awakened land, animated
/// after, is a 3/3.
#[test]
fn rising_miasma_awakened() {
    let s = Scenario::new()
        .hand(P0, &[RISING_MIASMA])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 7)
        .build();
    let land = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = cast_awakened(&s, &RISING_MIASMA, vec![Target::Object(land)]);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_awakened(&s, land, 3);
}

/// Ruinous Path: destroy target creature or planeswalker.
#[test]
fn ruinous_path_destroys() {
    let s = Scenario::new()
        .hand(P0, &[RUINOUS_PATH])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Black, 7)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let land = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let s = cast_awakened(
        &s,
        &RUINOUS_PATH,
        vec![Target::Object(angel), Target::Object(land)],
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_awakened(&s, land, 4);
}

/// Mind Raker: entering, it may process to make each opponent discard.
#[test]
fn mind_raker_processes_to_discard() {
    let s = Scenario::new()
        .hand(P0, &[MIND_RAKER])
        .hand(P1, &[FOREST])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &MIND_RAKER,
        vec![],
        Payment::from_pool(),
    )));
    let theirs = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&s, P0, theirs);
    let s = if s.pending.is_some() {
        let forest = s.find_in_hand(P1, &FOREST).unwrap();
        choose(&s, P1, vec![forest])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Wasteland Strangler: entering, it may process to give target creature
/// -3/-3.
#[test]
fn wasteland_strangler_processes_to_shrink() {
    let s = Scenario::new()
        .hand(P0, &[WASTELAND_STRANGLER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WASTELAND_STRANGLER,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let theirs = exiled_owned_by(&s, P1);
    let s = accept_and_choose(&resolve_top(&s), P0, theirs);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn hand_size(s: &GameState, p: PlayerId) -> usize {
    s.player(p).hand.len()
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

/// A position where P0 will gain 2 life by casting Courier Griffin.
fn life_gain_position(cards: &[OracleId]) -> GameState {
    Scenario::new()
        .battlefield(P0, cards)
        .hand(P0, &[COURIER_GRIFFIN])
        .mana(P0, ManaType::White, 4)
        .build()
}

/// Casts the Griffin and resolves it and its life gain.
fn gain_life(s: &GameState) -> GameState {
    settle(&cast_pool(s, &COURIER_GRIFFIN, vec![]))
}

#[test]
fn bloodbond_vampire_grows_when_you_gain_life() {
    let s = life_gain_position(&[BLOODBOND_VAMPIRE]);
    let v = bf(&s, P0, &BLOODBOND_VAMPIRE);
    let s = gain_life(&s);
    assert_eq!(counters(&s, v), 1);
    assert_eq!(s.power(v), Some(4));
}

#[test]
fn defiant_bloodlord_drains_the_amount_gained() {
    let s = life_gain_position(&[DEFIANT_BLOODLORD]);
    let s = cast_pool(&s, &COURIER_GRIFFIN, vec![]);
    let s = resolve_top(&s);
    let s = resolve_top(&s); // the Griffin's 2 life
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 22);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn kalastria_nightwatch_gains_flying_when_you_gain_life() {
    let s = life_gain_position(&[KALASTRIA_NIGHTWATCH]);
    let k = bf(&s, P0, &KALASTRIA_NIGHTWATCH);
    assert!(!s.has_keyword(k, Keyword::Flying));
    let s = gain_life(&s);
    assert!(s.has_keyword(k, Keyword::Flying));
}

#[test]
fn malakir_familiar_gets_plus_one_when_you_gain_life() {
    let s = life_gain_position(&[MALAKIR_FAMILIAR]);
    let f = bf(&s, P0, &MALAKIR_FAMILIAR);
    assert!(s.has_keyword(f, Keyword::Flying) && s.has_keyword(f, Keyword::Deathtouch));
    let s = gain_life(&s);
    assert_eq!((s.power(f), s.toughness(f)), (Some(3), Some(2)));
}

#[test]
fn nirkana_assassin_gains_deathtouch_when_you_gain_life() {
    let s = life_gain_position(&[NIRKANA_ASSASSIN]);
    let a = bf(&s, P0, &NIRKANA_ASSASSIN);
    assert!(!s.has_keyword(a, Keyword::Deathtouch));
    let s = gain_life(&s);
    assert!(s.has_keyword(a, Keyword::Deathtouch));
}

#[test]
fn carrier_thrall_leaves_a_scion_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[CARRIER_THRALL])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let t = bf(&s, P0, &CARRIER_THRALL);
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(t)],
        Payment::from_pool(),
    ));
    let scions = tokens_named(&s, P0, "Eldrazi Scion Token");
    assert_eq!(scions.len(), 1);
    assert_eq!(
        (s.power(scions[0]), s.toughness(scions[0])),
        (Some(1), Some(1))
    );
}

#[test]
fn demons_grasp_gives_minus_five() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUD_MANTA])
        .hand(P0, &[DEMONS_GRASP])
        .mana(P0, ManaType::Black, 5)
        .build();
    let manta = bf(&s, P1, &CLOUD_MANTA);
    let s = settle(&cast_pool(&s, &DEMONS_GRASP, vec![obj(manta)]));
    assert!(s.find_in_graveyard(P1, &CLOUD_MANTA).is_some());
}

#[test]
fn drana_pumps_each_attacking_creature_when_she_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRANA_LIBERATOR_OF_MALAKIR, BEAR_CUB, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let d = bf(&s, P0, &DRANA_LIBERATOR_OF_MALAKIR);
    let cubs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    assert!(s.has_keyword(d, Keyword::Flying) && s.has_keyword(d, Keyword::FirstStrike));
    // Drana and one Bear attack; the other Bear stays home.
    let s = advance_until(&attack(&s, P0, &[d, cubs[0]], P1), |s| {
        s.turn.step == Step::FirstStrikeCombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(counters(&s, d), 1);
    assert_eq!(counters(&s, cubs[0]), 1);
    assert_eq!(counters(&s, cubs[1]), 0);
}

#[test]
fn dutiful_return_returns_up_to_two_creature_cards() {
    let s = Scenario::new()
        .graveyard(P0, &[BEAR_CUB, CLOUD_MANTA, LIGHTNING_BOLT])
        .hand(P0, &[DUTIFUL_RETURN])
        .mana(P0, ManaType::Black, 4)
        .build();
    let a = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let b = s.find_in_graveyard(P0, &CLOUD_MANTA).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    // Not a creature card.
    assert!(
        try_cast(
            &s,
            P0,
            &DUTIFUL_RETURN,
            vec![obj(bolt)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &DUTIFUL_RETURN, vec![obj(a), obj(b)]));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_hand(P0, &CLOUD_MANTA).is_some());
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
}

#[test]
fn geyserfield_stalker_gets_plus_two_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[GEYSERFIELD_STALKER])
        .hand(P0, &[SWAMP])
        .build();
    let g = bf(&s, P0, &GEYSERFIELD_STALKER);
    assert!(s.has_keyword(g, Keyword::Menace));
    let s = settle(&play_land(&s, P0, &SWAMP));
    assert_eq!((s.power(g), s.toughness(g)), (Some(5), Some(4)));
}

#[test]
fn guul_draz_overseer_pumps_others_more_for_a_swamp() {
    let build = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[GUUL_DRAZ_OVERSEER, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[land])
            .build()
    };
    let s = build(FOREST);
    let cub = bf(&s, P0, &BEAR_CUB);
    let overseer = bf(&s, P0, &GUUL_DRAZ_OVERSEER);
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!(s.power(cub), Some(3));
    assert_eq!(s.power(overseer), Some(3), "other creatures only");
    assert_eq!(s.power(bf(&s, P1, &BEAR_CUB)), Some(2));
    let s = build(SWAMP);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&play_land(&s, P0, &SWAMP));
    assert_eq!(s.power(cub), Some(4), "+2/+0 instead of +1/+0");
}

#[test]
fn hagra_sharpshooter_gives_minus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[HAGRA_SHARPSHOOTER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Black, 5)
        .build();
    let h = bf(&s, P0, &HAGRA_SHARPSHOOTER);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, h, "-1/-1");
    let s = settle(&activate(&s, P0, h, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(1), Some(1)));
}

#[test]
fn kalastria_healer_drains_on_rally() {
    let s = Scenario::new()
        .battlefield(P0, &[KALASTRIA_HEALER])
        .hand(P0, &[EXPEDITION_ENVOY, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // A non-Ally doesn't trigger it.
    let n = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert_eq!((life(&n, P0), life(&n, P1)), (20, 20));
    let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
}

#[test]
fn kalastria_healer_triggers_on_itself() {
    let s = Scenario::new()
        .hand(P0, &[KALASTRIA_HEALER])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = settle(&cast_pool(&s, &KALASTRIA_HEALER, vec![]));
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
}

#[test]
fn ob_nixilis_plus_one_draws_and_loses_life() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_REIGNITED])
        .unknown_library(P0, 5)
        .build();
    let o = bf(&s, P0, &OB_NIXILIS_REIGNITED);
    let i = ability_index(&s, o, "draw a card");
    let s = settle(&activate(&s, P0, o, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(life(&s, P0), 19);
    assert_eq!(s.object(o).unwrap().counter(&CounterKind::Loyalty), 6);
}

#[test]
fn ob_nixilis_minus_three_destroys_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_REIGNITED])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let o = bf(&s, P0, &OB_NIXILIS_REIGNITED);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, o, "Destroy target creature");
    let s = settle(&activate(&s, P0, o, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(o).unwrap().counter(&CounterKind::Loyalty), 2);
}

#[test]
fn ob_nixilis_ultimate_gives_the_opponent_an_emblem_that_punishes_any_draw() {
    let s = Scenario::new()
        .battlefield(P0, &[OB_NIXILIS_REIGNITED])
        .counters(P0, &OB_NIXILIS_REIGNITED, CounterKind::Loyalty, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let o = bf(&s, P0, &OB_NIXILIS_REIGNITED);
    let i = ability_index(&s, o, "emblem");
    let s =
        settle(&activate(&s, P0, o, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    // P1 loses 2 life whenever a player draws: here, at their own draw step.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    let s = settle(&advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Draw && !s.stack.is_empty()
    }));
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn painful_truths_draws_and_loses_life_per_color() {
    let s = Scenario::new()
        .hand(P0, &[PAINFUL_TRUTHS])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast_pool(&s, &PAINFUL_TRUTHS, vec![]));
    assert_eq!(hand_size(&s, P0), 3);
    assert_eq!(life(&s, P0), 17);
    let s = Scenario::new()
        .hand(P0, &[PAINFUL_TRUTHS])
        .mana(P0, ManaType::Black, 3)
        .unknown_library(P0, 10)
        .build();
    let s = settle(&cast_pool(&s, &PAINFUL_TRUTHS, vec![]));
    assert_eq!(hand_size(&s, P0), 1);
    assert_eq!(life(&s, P0), 19);
}

#[test]
fn retreat_to_hagra_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RETREAT_TO_HAGRA, BEAR_CUB])
            .hand(P0, &[FOREST])
            .build()
    };
    let s = build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &FOREST);
    let s = option(&s, P0, 0);
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = settle(&s);
    assert_eq!(s.power(cub), Some(3));
    assert!(s.has_keyword(cub, Keyword::Deathtouch));
    let s = play_land_drain();
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
}

fn play_land_drain() -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[RETREAT_TO_HAGRA])
        .hand(P0, &[FOREST])
        .build();
    let s = play_land(&s, P0, &FOREST);
    settle(&option(&s, P0, 1))
}

#[test]
fn voracious_null_sacrifices_another_creature_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[VORACIOUS_NULL, BEAR_CUB])
        .mana(P0, ManaType::Black, 2)
        .build();
    let n = bf(&s, P0, &VORACIOUS_NULL);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, n, "Sacrifice another");
    // It can't sacrifice itself.
    assert!(
        activate(
            &s,
            P0,
            n,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(n)],
                ..Payment::default()
            }
        )
        .is_err()
    );
    let s = settle(
        &activate(
            &s,
            P0,
            n,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Sacrifice(cub)],
                ..Payment::default()
            },
        )
        .unwrap(),
    );
    assert_eq!(counters(&s, n), 2);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn zulaport_cutthroat_drains_when_it_or_another_creature_you_control_dies() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[ZULAPORT_CUTTHROAT, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 2)
            .build()
    };
    let bolt = |s: &GameState, target: ObjectId| {
        let mut s = s.clone();
        s.priority = Some(P1);
        settle(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![obj(target)],
            Payment::from_pool(),
        ))
    };
    // Another creature of yours dying.
    let s = build();
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let s = bolt(&s, mine);
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
    // Itself.
    let s = build();
    let c = bf(&s, P0, &ZULAPORT_CUTTHROAT);
    let s = bolt(&s, c);
    assert_eq!((life(&s, P0), life(&s, P1)), (21, 19));
    // An opposing creature dying doesn't.
    let s = build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = bolt(&s, theirs);
    assert_eq!((life(&s, P0), life(&s, P1)), (20, 20));
}

// ----- Rulings -----

/// Ruling: two lifelinkers dealing combat damage are two life-gaining
/// events: two counters.
#[test]
fn bloodbond_vampire_triggers_once_per_life_gaining_event() {
    let lifelinker = |n: &str| {
        CardDefinition::creature(
            OracleId::new(format!("bfz-b-{n}")),
            n,
            "{0}",
            &["Cat"],
            1,
            1,
        )
        .with_keywords(&[Keyword::Lifelink])
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODBOND_VAMPIRE])
        .permanent(P0, lifelinker("Linker A"))
        .permanent(P0, lifelinker("Linker B"))
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let v = bf(&s, P0, &BLOODBOND_VAMPIRE);
    let a = s.find_on_battlefield_named(P0, "Linker A").unwrap();
    let b = s.find_on_battlefield_named(P0, "Linker B").unwrap();
    let s = advance_until(&attack(&s, P0, &[a, b], P1), |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert_eq!(counters(&s, v), 2);
}

/// Ruling: Drana's counters come after her first-strike damage, so the
/// other attacker deals more in the regular damage step.
#[test]
fn drana_counters_arrive_before_regular_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DRANA_LIBERATOR_OF_MALAKIR, BEAR_CUB])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let d = bf(&s, P0, &DRANA_LIBERATOR_OF_MALAKIR);
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&attack(&s, P0, &[d, cub], P1), |s| {
        s.turn.step == Step::EndOfCombat
    });
    // Drana 2 (first strike), then the Bear with its counter: 3.
    assert_eq!(life(&s, P1), 15);
    assert_eq!(s.power(d), Some(3));
}

/// Ruling: -1/-1 is not a -1/-1 counter: +1/+1 counters stay.
#[test]
fn hagra_sharpshooter_leaves_counters_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[HAGRA_SHARPSHOOTER])
        .battlefield(P1, &[BEAR_CUB])
        .counters(P1, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 5)
        .build();
    let h = bf(&s, P0, &HAGRA_SHARPSHOOTER);
    let cub = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, h, "-1/-1");
    let s = settle(&activate(&s, P0, h, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, cub), 1);
    assert_eq!(s.power(cub), Some(2));
}

/// Ruling: Cutthroat dying at the same time as another creature triggers
/// for that creature too.
#[test]
fn zulaport_cutthroat_triggers_for_creatures_dying_with_it() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ZULAPORT_CUTTHROAT, BEAR_CUB])
        .hand(P1, &[WRATH_OF_GOD])
        .mana(P1, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P1, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert_eq!((life(&s, P0), life(&s, P1)), (22, 18));
}
