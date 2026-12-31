//! Behaviour tests for the red Shadows over Innistrad (SOI) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

/// A turn-1 position with a werewolf (back face up when `back`) and bolts
/// for both players, libraries for both.
fn werewolf_position(card: &OracleId, back: bool) -> GameState {
    let sc = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5);
    if back {
        sc.battlefield_transformed(P0, std::slice::from_ref(card))
            .build()
    } else {
        sc.battlefield(P0, std::slice::from_ref(card)).build()
    }
}

fn bolt_face(s: &GameState, p: PlayerId) -> GameState {
    let other = if p == P0 { P1 } else { P0 };
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![Target::Player(other)],
        Payment::from_pool(),
    ))
}

/// Runs to the next turn's upkeep (resolving the werewolf trigger if it
/// triggered), stopping at the draw step.
fn next_upkeep(s: &GameState) -> GameState {
    let s = advance_until(s, |s| {
        s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    if s.stack.is_empty() {
        s
    } else {
        resolve_top(&s)
    }
}

/// The old-style werewolf pair: no spells transforms the front; two spells
/// by one player transform the back; one spell each (or none) doesn't.
fn check_werewolf(card: &OracleId, front_p: i32, back_p: i32) {
    let s = werewolf_position(card, false);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p));
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells");
    let s = bolt_face(&werewolf_position(card, false), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "one spell");
    let s = bolt_face(&bolt_face(&werewolf_position(card, true), P0), P0);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(front_p), "two spells");
    let mut s = bolt_face(&werewolf_position(card, true), P0);
    s.priority = Some(P1);
    let s = bolt_face(&s, P1);
    let s = next_upkeep(&s);
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "a spell each");
    let s = next_upkeep(&werewolf_position(card, true));
    assert_eq!(s.power(bf(&s, P0, card)), Some(back_p), "no spells: stays");
}

#[test]
fn breakneck_rider_transforms_and_back() {
    check_werewolf(&BREAKNECK_RIDER_NECK_BREAKER, 3, 4);
}

#[test]
fn neck_breaker_gives_attackers_plus_one_and_trample() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield_transformed(P0, &[BREAKNECK_RIDER_NECK_BREAKER])
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    assert_eq!(s.power(mine), Some(2), "not attacking");
    let s = attack(&s, P0, &[mine], P1);
    assert_eq!(s.power(mine), Some(3));
    assert!(s.has_keyword(mine, Keyword::Trample));
    let theirs = bf(&s, P1, &BEAR_CUB);
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
}

fn damage_on(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().damage
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn resolve_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        assert!(s.pending.is_none(), "unexpected decision {:?}", s.pending);
        s = resolve_top(&s);
    }
    s
}

/// Discards `card` from P0's hand with the test discarder (`sc` has the
/// hand and mana) and resolves the madness trigger: the cast is offered.
fn discard_for_madness(sc: Scenario, card: &OracleId) -> GameState {
    let s = sc.permanent(P0, discarder()).build();
    let c = s.find_in_hand(P0, card).unwrap();
    let d = s.find_on_battlefield_named(P0, "Discarder").unwrap();
    let s = activate(
        &s,
        P0,
        d,
        0,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(c)],
            ..Payment::default()
        },
    )
    .unwrap();
    resolve_top(&s)
}

/// Casts the card offered by the pending madness decision for its madness
/// cost (X when given).
fn cast_madness(s: &GameState, targets: Vec<Target>, x: Option<u32>) -> GameState {
    let card = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { card, .. },
            ..
        }) => *card,
        other => panic!("no madness offer: {other:?}"),
    };
    let payment = Payment {
        alternative: Some(AlternativeCost::Madness),
        ..Payment::from_pool()
    };
    let mut b = GameAction::cast(P0, card).targets(targets).payment(payment);
    if let Some(x) = x {
        b = b.x(x);
    }
    act(s, b.build())
}

fn bolt(s: &GameState, p: PlayerId, target: Target) -> GameState {
    resolve_top(&cast(
        s,
        p,
        &LIGHTNING_BOLT,
        vec![target],
        Payment::from_pool(),
    ))
}

// ----- Madness cards

#[test]
fn fiery_temper_deals_three() {
    let s = Scenario::new()
        .hand(P0, &[FIERY_TEMPER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIERY_TEMPER,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn fiery_temper_madness_for_r_or_declined() {
    let sc = || {
        Scenario::new()
            .hand(P0, &[FIERY_TEMPER])
            .mana(P0, ManaType::Red, 1)
    };
    let s = discard_for_madness(sc(), &FIERY_TEMPER);
    let s = cast_madness(&s, vec![Target::Player(P1)], None);
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{R}}");
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 17);
    assert!(in_gy(&s, P0, &FIERY_TEMPER));
    // Declined: the card goes to the graveyard.
    let s = discard_for_madness(sc(), &FIERY_TEMPER);
    let s = option(&s, P0, 0);
    assert!(in_gy(&s, P0, &FIERY_TEMPER));
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn bloodmad_vampire_grows_on_combat_damage_to_a_player() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BLOODMAD_VAMPIRE])
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let v = bf(&s, P0, &BLOODMAD_VAMPIRE);
    let counters = |s: &GameState| s.object(v).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let bear = bf(&s, P1, &BEAR_CUB);
    // Blocked: the damage goes to the blocker, not a player: no counter.
    let b = advance_until(&attack(&s, P0, &[v], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let b = block(&b, P1, bear, v);
    let b = advance_until(&b, |s| s.turn.step == Step::EndOfCombat);
    assert!(in_gy(&b, P0, &BLOODMAD_VAMPIRE), "the 4/1 dies to the Bear");
    assert_eq!(life(&b, P1), 20);
    // Unblocked: 4 damage, then the counter.
    let u = advance_until(&attack(&s, P0, &[v], P1), |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    });
    let u = resolve_all(&u);
    assert_eq!(life(&u, P1), 16);
    assert_eq!(counters(&u), 1);
    assert_eq!(u.power(v), Some(5));
}

#[test]
fn bloodmad_vampire_madness_cost() {
    let sc = Scenario::new()
        .hand(P0, &[BLOODMAD_VAMPIRE])
        .mana(P0, ManaType::Red, 2);
    let s = discard_for_madness(sc, &BLOODMAD_VAMPIRE);
    let s = cast_madness(&s, vec![], None);
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{1}}{{R}}");
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BLOODMAD_VAMPIRE).is_some());
}

#[test]
fn incorrigible_youths_has_haste_and_madness() {
    let sc = Scenario::new()
        .hand(P0, &[INCORRIGIBLE_YOUTHS])
        .mana(P0, ManaType::Red, 3);
    let s = discard_for_madness(sc, &INCORRIGIBLE_YOUTHS);
    let s = cast_madness(&s, vec![], None);
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{2}}{{R}}");
    let s = resolve_all(&s);
    let y = bf(&s, P0, &INCORRIGIBLE_YOUTHS);
    assert!(s.has_keyword(y, Keyword::Haste));
    assert_eq!((s.power(y), s.toughness(y)), (Some(4), Some(3)));
}

#[test]
fn avacyns_judgment_divides_two_damage() {
    let s = Scenario::new()
        .hand(P0, &[AVACYNS_JUDGMENT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    // Three damage can't be divided from the printed 2.
    assert!(
        try_cast(
            &s,
            P0,
            &AVACYNS_JUDGMENT,
            vec![Target::Player(P1), Target::Player(P1), obj(bear)],
            Payment::from_pool(),
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVACYNS_JUDGMENT,
        vec![Target::Player(P1), obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 19);
    assert_eq!(damage_on(&s, bear), 1);
}

#[test]
fn avacyns_judgment_madness_divides_x() {
    let sc = Scenario::new()
        .hand(P0, &[AVACYNS_JUDGMENT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4);
    let s = discard_for_madness(sc, &AVACYNS_JUDGMENT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_madness(
        &s,
        vec![Target::Player(P1), Target::Player(P1), obj(bear)],
        Some(3),
    );
    assert!(s.player(P0).mana_pool.is_empty(), "paid {{3}}{{R}}");
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(damage_on(&s, bear), 1);
}

/// Ruling: when some targets are illegal on resolution, the rest still take
/// the original division.
#[test]
fn avacyns_judgment_still_hits_the_remaining_legal_targets() {
    let s = Scenario::new()
        .hand(P0, &[AVACYNS_JUDGMENT, LIGHTNING_BOLT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast(
        &s,
        P0,
        &AVACYNS_JUDGMENT,
        vec![Target::Player(P1), obj(bear)],
        Payment::from_pool(),
    );
    // In response the Bear dies.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert!(in_gy(&s, P1, &BEAR_CUB));
    assert_eq!(life(&s, P1), 19, "1 damage to the player still");
}

/// Ruling: Geistblast's copy of a madness Avacyn's Judgment has the same X
/// and the same division.
#[test]
fn geistblast_copy_of_avacyns_judgment_keeps_x_and_division() {
    let sc = Scenario::new()
        .hand(P0, &[AVACYNS_JUDGMENT])
        .graveyard(P0, &[GEISTBLAST])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4);
    let s = discard_for_madness(sc, &AVACYNS_JUDGMENT);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_madness(
        &s,
        vec![Target::Player(P1), Target::Player(P1), obj(bear)],
        Some(3),
    );
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 3);
    let s = s;
    let spell = s
        .stack
        .iter()
        .map(|e| e.source_object())
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(AVACYNS_JUDGMENT))
        .expect("the Judgment on the stack");
    let g = s.find_in_graveyard(P0, &GEISTBLAST).unwrap();
    let i = ability_index(&s, g, "Copy target");
    let s = activate(&s, P0, g, i, vec![obj(spell)], Payment::from_pool()).unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::NewTargets { copy: true, .. },
            ..
        })
    ));
    let s = choose_targets(
        &s,
        P0,
        vec![Target::Player(P1), Target::Player(P1), obj(bear)],
    );
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 16, "2 + 2 from the copy and the original");
    assert!(in_gy(&s, P1, &BEAR_CUB), "1 + 1 damage");
}

// ----- Werewolves

#[test]
fn convicted_killer_transforms_and_back() {
    check_werewolf(&CONVICTED_KILLER_BRANDED_HOWLER, 2, 4);
}

#[test]
fn gatstaf_arsonists_transforms_and_back() {
    check_werewolf(&GATSTAF_ARSONISTS_GATSTAF_RAVAGERS, 5, 6);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[GATSTAF_ARSONISTS_GATSTAF_RAVAGERS])
        .build();
    let r = bf(&s, P0, &GATSTAF_ARSONISTS_GATSTAF_RAVAGERS);
    assert!(s.has_keyword(r, Keyword::Menace));
    assert_eq!(s.toughness(r), Some(5));
}

#[test]
fn geier_reach_bandit_transforms_and_back() {
    check_werewolf(&GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA, 3, 4);
    let s = Scenario::new()
        .battlefield(P0, &[GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA])
        .build();
    let b = bf(&s, P0, &GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA);
    assert!(s.has_keyword(b, Keyword::Haste));
}

#[test]
fn vildin_pack_alpha_may_transform_entering_werewolves_you_control() {
    let base = |p: PlayerId| {
        Scenario::new()
            .active_player(p)
            .battlefield_transformed(P0, &[GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA])
            .hand(p, &[CONVICTED_KILLER_BRANDED_HOWLER, HULKING_DEVIL])
            .mana(p, ManaType::Red, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // Yes: it transforms (a 2/2 front becomes the 4/4 back).
    let s = base(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONVICTED_KILLER_BRANDED_HOWLER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the enters trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let k = bf(&s, P0, &CONVICTED_KILLER_BRANDED_HOWLER);
    assert_eq!(s.power(k), Some(4));
    // No: it stays.
    let s = base(P0);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONVICTED_KILLER_BRANDED_HOWLER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    let k = bf(&s, P0, &CONVICTED_KILLER_BRANDED_HOWLER);
    assert_eq!(s.power(k), Some(2));
    // A non-Werewolf entering doesn't trigger.
    let s = base(P0);
    let s = resolve_top(&cast(&s, P0, &HULKING_DEVIL, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

#[test]
fn vildin_pack_alpha_ignores_an_opponents_werewolf() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield_transformed(P0, &[GEIER_REACH_BANDIT_VILDIN_PACK_ALPHA])
        .hand(P1, &[CONVICTED_KILLER_BRANDED_HOWLER])
        .mana(P1, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &CONVICTED_KILLER_BRANDED_HOWLER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert_eq!(
        s.power(bf(&s, P1, &CONVICTED_KILLER_BRANDED_HOWLER)),
        Some(2)
    );
}

// ----- Wolves and Devils

#[test]
fn hulking_devil_is_five_two() {
    let s = Scenario::new().battlefield(P0, &[HULKING_DEVIL]).build();
    let d = bf(&s, P0, &HULKING_DEVIL);
    assert_eq!((s.power(d), s.toughness(d)), (Some(5), Some(2)));
}

#[test]
fn ember_eye_wolf_has_haste_and_firebreathing() {
    let s = Scenario::new()
        .hand(P0, &[EMBER_EYE_WOLF])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &EMBER_EYE_WOLF, vec![], Payment::from_pool()));
    let w = bf(&s, P0, &EMBER_EYE_WOLF);
    assert!(s.has_keyword(w, Keyword::Haste));
    assert_eq!(s.power(w), Some(1));
    let i = ability_index(&s, w, "+2/+0");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(w), Some(3));
    assert_eq!(s.toughness(w), Some(2));
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(w), Some(5));
    // Until end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert_eq!(s.power(w), Some(1));
}

/// P1 has `blockers` and P0 attacks with a Bear Cub: whether P1 can declare
/// `blocker` blocking it.
fn can_block(blockers: &[OracleId], mine: &[OracleId], who: usize) -> bool {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, blockers)
        .battlefield(P0, mine)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let blocker = s.find_all_on_battlefield(P1, &blockers[who])[0];
    let s = advance_until(&attack(&s, P0, &[bear], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker,
                attacker: bear,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn howlpack_wolf_blocks_only_with_another_wolf_or_werewolf() {
    assert!(!can_block(&[HOWLPACK_WOLF], &[], 0), "alone");
    assert!(
        !can_block(&[HOWLPACK_WOLF, BEAR_CUB], &[], 0),
        "a Bear isn't a Wolf"
    );
    assert!(
        !can_block(&[HOWLPACK_WOLF], &[EMBER_EYE_WOLF], 0),
        "an opponent's Wolf doesn't count"
    );
    assert!(
        can_block(&[HOWLPACK_WOLF, EMBER_EYE_WOLF], &[], 0),
        "a Wolf"
    );
    assert!(
        can_block(&[HOWLPACK_WOLF, CONVICTED_KILLER_BRANDED_HOWLER], &[], 0),
        "a Werewolf"
    );
    assert!(
        can_block(&[HOWLPACK_WOLF, HOWLPACK_WOLF], &[], 0),
        "two Howlpack Wolves can both block"
    );
}

#[test]
fn dance_with_devils_makes_two_devils_that_ping() {
    let s = Scenario::new()
        .hand(P0, &[DANCE_WITH_DEVILS, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DANCE_WITH_DEVILS,
        vec![],
        Payment::from_pool(),
    ));
    let devils = tokens_named(&s, P0, "Devil Token");
    assert_eq!(devils.len(), 2);
    let d = devils[0];
    assert_eq!((s.power(d), s.toughness(d)), (Some(1), Some(1)));
    // One dies: it deals 1 damage to any target.
    let s = cast(&s, P0, &LIGHTNING_BOLT, vec![obj(d)], Payment::from_pool());
    let s = resolve_top(&s);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(tokens_named(&s, P0, "Devil Token").len(), 1);
}

#[test]
fn devils_die_and_deal_one_damage() {
    let s = Scenario::new()
        .hand(P0, &[DEVILS_PLAYGROUND, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEVILS_PLAYGROUND,
        vec![],
        Payment::from_pool(),
    ));
    let devils = tokens_named(&s, P0, "Devil Token");
    assert_eq!(devils.len(), 4);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![obj(devils[0])],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 19);
    assert_eq!(tokens_named(&s, P0, "Devil Token").len(), 3);
}

// ----- Spells

#[test]
fn inner_struggle_damages_a_creature_by_its_own_power() {
    let s = Scenario::new()
        .hand(P0, &[INNER_STRUGGLE, INNER_STRUGGLE])
        .battlefield(P1, &[BEAR_CUB, GOLDNIGHT_CASTIGATOR])
        .mana(P0, ManaType::Red, 8)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let big = bf(&s, P1, &GOLDNIGHT_CASTIGATOR);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INNER_STRUGGLE,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &BEAR_CUB), "2 damage kills the 2/2");
    // Goldnight Castigator: 4 power, doubled to 8 against its own 9 toughness.
    let s = resolve_top(&cast(
        &s,
        P0,
        &INNER_STRUGGLE,
        vec![obj(big)],
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, big), 8);
}

#[test]
fn burn_from_within_exiles_a_damaged_creature_that_dies() {
    let s = Scenario::new()
        .hand(P0, &[BURN_FROM_WITHIN])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BURN_FROM_WITHIN,
        vec![obj(bear)],
        3,
        Payment::from_pool(),
    ));
    assert!(!in_gy(&s, P1, &BEAR_CUB));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Bear Cub")
    );
}

#[test]
fn burn_from_within_to_a_player_and_with_x_zero() {
    let s = Scenario::new()
        .hand(P0, &[BURN_FROM_WITHIN, BURN_FROM_WITHIN, LIGHTNING_BOLT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BURN_FROM_WITHIN,
        vec![Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 17);
    // X = 0 deals no damage: the creature isn't exiled when it dies later.
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BURN_FROM_WITHIN,
        vec![obj(bear)],
        0,
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, bear), 0);
    let s = destroy_by_bolt(&s, bear);
    assert!(in_gy(&s, P1, &BEAR_CUB));
}

/// P0 kills `target` with a Lightning Bolt (mana from `Scenario::mana`).
fn destroy_by_bolt(s: &GameState, target: ObjectId) -> GameState {
    let mut s = s.clone();
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    bolt(&s, P0, obj(target))
}

#[test]
fn burn_from_within_exiles_a_creature_that_dies_later_this_turn() {
    let s = Scenario::new()
        .hand(P0, &[BURN_FROM_WITHIN, LIGHTNING_BOLT])
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Red, 4)
        .build();
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BURN_FROM_WITHIN,
        vec![obj(m)],
        1,
        Payment::from_pool(),
    ));
    assert_eq!(damage_on(&s, m), 1);
    let s = bolt(&s, P0, obj(m));
    assert!(!in_gy(&s, P1, &CANYON_MINOTAUR));
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Canyon Minotaur")
    );
}

#[test]
fn burn_from_within_removes_indestructible() {
    let tough = CardDefinition::creature(OracleId::new("test-tough"), "Tough", "{2}", &[], 1, 3)
        .with_keywords(&[Keyword::Indestructible]);
    let s = Scenario::new()
        .hand(P0, &[BURN_FROM_WITHIN])
        .permanent(P1, tough)
        .mana(P0, ManaType::Red, 4)
        .build();
    let t = s.find_on_battlefield_named(P1, "Tough").unwrap();
    assert!(s.has_keyword(t, Keyword::Indestructible));
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &BURN_FROM_WITHIN,
        vec![obj(t)],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P1, "Tough").is_none(), "exiled");
}

#[test]
fn dissension_in_the_ranks_makes_two_blockers_fight() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                BEAR_CUB,
                CANYON_MINOTAUR,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEAR_CUB, CANYON_MINOTAUR, HULKING_DEVIL])
        .hand(P0, &[DISSENSION_IN_THE_RANKS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let my_bear = bf(&s, P0, &BEAR_CUB);
    let my_min = bf(&s, P0, &CANYON_MINOTAUR);
    let bear = bf(&s, P1, &BEAR_CUB);
    let min = bf(&s, P1, &CANYON_MINOTAUR);
    let devil = bf(&s, P1, &HULKING_DEVIL);
    let lands = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = advance_until(&attack(&s, P0, &[my_bear, my_min], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: bear,
                    attacker: my_bear,
                },
                BlockDeclaration {
                    blocker: min,
                    attacker: my_min,
                },
            ],
        )
        .build(),
    );
    let try_it = |a: ObjectId, b: ObjectId| {
        try_cast(
            &s,
            P0,
            &DISSENSION_IN_THE_RANKS,
            vec![obj(a), obj(b)],
            Payment::tap(&lands),
        )
    };
    assert!(try_it(bear, devil).is_err(), "not blocking");
    assert!(try_it(my_bear, bear).is_err(), "attackers aren't blocking");
    assert!(try_it(bear, bear).is_err(), "another target");
    let s = resolve_top(&try_it(bear, min).unwrap());
    assert!(in_gy(&s, P1, &BEAR_CUB), "the 2/2 loses the fight");
    assert_eq!(damage_on(&s, min), 2);
}

#[test]
fn geistblast_deals_two_and_copies_a_spell_from_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[GEISTBLAST, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GEISTBLAST,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 18);
    assert!(in_gy(&s, P0, &GEISTBLAST));
    // Copy a Lightning Bolt: {2}{U}, exile it from the graveyard.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    s.player_mut(P0).mana_pool.add(ManaType::Blue, 3);
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let g = s.find_in_graveyard(P0, &GEISTBLAST).unwrap();
    let i = ability_index(&s, g, "Copy target");
    let s = activate(&s, P0, g, i, vec![obj(spell)], Payment::from_pool()).unwrap();
    assert!(
        s.find_in_graveyard(P0, &GEISTBLAST).is_none(),
        "exiled as a cost"
    );
    // The copy may get new targets: keep them, or choose another.
    let resolve_copy = |s: &GameState, target: Target| {
        let s = resolve_top(s);
        assert!(matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::NewTargets { copy: true, .. },
                ..
            })
        ));
        resolve_all(&choose_targets(&s, P0, vec![target]))
    };
    let kept = resolve_copy(&s, Target::Player(P1));
    assert_eq!(life(&resolve_all(&kept), P1), 12, "copy and original");
    let moved = resolve_copy(&s, Target::Player(P0));
    let moved = resolve_all(&moved);
    assert_eq!(life(&moved, P0), 17);
    assert_eq!(life(&moved, P1), 15);
}

#[test]
fn geistblast_can_only_copy_your_own_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .graveyard(P0, &[GEISTBLAST])
        .mana(P1, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let spell = s.stack[0].source_object();
    let g = s.find_in_graveyard(P0, &GEISTBLAST).unwrap();
    let s = act(&s, GameAction::pass(P1));
    let i = ability_index(&s, g, "Copy target");
    assert!(activate(&s, P0, g, i, vec![obj(spell)], Payment::from_pool()).is_err());
}

// ----- Creatures with damage and delirium

#[test]
fn gibbering_fiend_pings_on_entering_and_with_delirium() {
    let s = Scenario::new()
        .hand(P0, &[GIBBERING_FIEND])
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIBBERING_FIEND,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert_eq!(life(&s, P1), 19);
    // The opponent's upkeep: delirium needs four card types.
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[GIBBERING_FIEND])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let four = [LIGHTNING_BOLT, BEAR_CUB, MOUNTAIN, BURN_FROM_WITHIN];
    let s = advance_until(&with(&four), |s| {
        s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    assert_eq!(s.turn.step, Step::Upkeep);
    let s = resolve_all(&s);
    assert_eq!(life(&s, P1), 19);
    let s = advance_until(&with(&four[..3]), |s| {
        s.turn.number == 2 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    assert_eq!(s.turn.step, Step::Draw, "three types: no trigger");
    assert_eq!(life(&s, P1), 20);
    // Not at its controller's own upkeep.
    let s = advance_until(&with(&four), |s| {
        s.turn.number == 3 && (!s.stack.is_empty() || s.turn.step == Step::Draw)
    });
    assert_eq!(s.turn.number, 3);
}

#[test]
fn goldnight_castigator_doubles_damage_to_you_and_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDNIGHT_CASTIGATOR])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = bf(&s, P0, &GOLDNIGHT_CASTIGATOR);
    assert!(s.has_keyword(c, Keyword::Flying) && s.has_keyword(c, Keyword::Haste));
    let s = bolt(&s, P0, Target::Player(P0));
    assert_eq!(life(&s, P0), 14, "3 doubled");
    let s = bolt(&s, P0, obj(c));
    assert_eq!(damage_on(&s, c), 6);
    // The opponent isn't affected.
    let s = Scenario::new()
        .battlefield(P0, &[GOLDNIGHT_CASTIGATOR])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = bolt(&s, P0, Target::Player(P1));
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn two_goldnight_castigators_quadruple_damage_to_you_but_double_to_each_other() {
    let s = Scenario::new()
        .battlefield(P0, &[GOLDNIGHT_CASTIGATOR, GOLDNIGHT_CASTIGATOR])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let c = s.find_all_on_battlefield(P0, &GOLDNIGHT_CASTIGATOR)[0];
    let s = bolt(&s, P0, Target::Player(P0));
    assert_eq!(life(&s, P0), 8, "3 x 4");
    let s = bolt(&s, P0, obj(c));
    assert_eq!(damage_on(&s, c), 6, "only its own doubling");
}

#[test]
fn flameblade_angel_pings_the_controller_of_a_damaging_source() {
    let sc = |extra: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .battlefield(P0, &[FLAMEBLADE_ANGEL])
            .battlefield(P0, extra)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    // Damage to you.
    let s = sc(&[]);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    assert_eq!(life(&s, P0), 17);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(life(&s, P1), 19);
    // Declined.
    let s = sc(&[]);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert_eq!(life(&s, P1), 20);
    // Damage to a permanent you control.
    let s = sc(&[BEAR_CUB]);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!(life(&s, P1), 19);
    // Damage to the opponent's own permanent doesn't trigger.
    let s = sc(&[]);
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
}

fn is_tapped(s: &GameState, id: ObjectId) -> bool {
    s.object(id).unwrap().tapped
}

/// Advances to P0's declare-attackers decision.
fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Whether P1 may declare `blocker` blocking `attacker`.
fn may_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

#[test]
fn insolent_neonate_has_menace_and_cycles_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[INSOLENT_NEONATE])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let n = bf(&s, P0, &INSOLENT_NEONATE);
    assert!(s.has_keyword(n, Keyword::Menace));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, n, "Discard a card");
    // The discard is part of the cost.
    assert!(activate(&s, P0, n, i, vec![], Payment::default()).is_err());
    let s = activate(
        &s,
        P0,
        n,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(in_gy(&s, P0, &INSOLENT_NEONATE), "sacrificed as a cost");
    assert!(in_gy(&s, P0, &BEAR_CUB));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some(), "drew");
}

#[test]
fn kessig_forgemaster_transforms_and_back() {
    check_werewolf(&KESSIG_FORGEMASTER_FLAMEHEART_WEREWOLF, 2, 3);
}

#[test]
fn kessig_forgemaster_damages_what_it_blocks_and_what_blocks_it() {
    for (transformed, dmg) in [(false, 1), (true, 2)] {
        let card = KESSIG_FORGEMASTER_FLAMEHEART_WEREWOLF;
        let build = |sc: Scenario| {
            if transformed {
                sc.battlefield_transformed(P0, std::slice::from_ref(&card))
            } else {
                sc.battlefield(P0, std::slice::from_ref(&card))
            }
        };
        // It blocks.
        let s = build(
            Scenario::new()
                .active_player(P1)
                .step(Step::DeclareAttackers)
                .battlefield(P1, &[CANYON_MINOTAUR])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5),
        )
        .build();
        let devil = bf(&s, P1, &CANYON_MINOTAUR);
        let f = bf(&s, P0, &card);
        let s = advance_until(&attack(&s, P1, &[devil], P0), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P0, f, devil);
        let s = resolve_top(&s);
        assert_eq!(damage_on(&s, devil), dmg, "blocks");
        // It becomes blocked.
        let s = build(
            Scenario::new()
                .step(Step::DeclareAttackers)
                .battlefield(P1, &[CANYON_MINOTAUR])
                .unknown_library(P0, 5)
                .unknown_library(P1, 5),
        )
        .build();
        let devil = bf(&s, P1, &CANYON_MINOTAUR);
        let f = bf(&s, P0, &card);
        let s = advance_until(&attack(&s, P0, &[f], P1), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, devil, f);
        let s = resolve_top(&s);
        assert_eq!(damage_on(&s, devil), dmg, "becomes blocked");
    }
}

#[test]
fn lightning_axe_discards_a_card_or_pays_five() {
    let sc = |mana: u32| {
        Scenario::new()
            .hand(P0, &[LIGHTNING_AXE, ISLAND])
            .battlefield(P1, &[HULKING_DEVIL])
            .mana(P0, ManaType::Red, mana)
            .build()
    };
    let s = sc(1);
    let devil = bf(&s, P1, &HULKING_DEVIL);
    // Neither: refused.
    assert!(
        try_cast(
            &s,
            P0,
            &LIGHTNING_AXE,
            vec![obj(devil)],
            Payment::from_pool()
        )
        .is_err()
    );
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let discard = Payment {
        additional: vec![AdditionalCost::Discard(island)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(&s, P0, &LIGHTNING_AXE, vec![obj(devil)], discard));
    assert!(in_gy(&s, P1, &HULKING_DEVIL), "5 damage");
    assert!(in_gy(&s, P0, &ISLAND));
    // Paying {5} instead keeps the card.
    let s = sc(6);
    let devil = bf(&s, P1, &HULKING_DEVIL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_AXE,
        vec![obj(devil)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &HULKING_DEVIL));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

#[test]
fn mad_prophet_has_haste_and_loots() {
    let s = Scenario::new()
        .battlefield(P0, &[MAD_PROPHET])
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[ISLAND])
        .build();
    let m = bf(&s, P0, &MAD_PROPHET);
    assert!(s.has_keyword(m, Keyword::Haste));
    let bear = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let i = ability_index(&s, m, "Discard a card");
    let s = activate(
        &s,
        P0,
        m,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Discard(bear)],
            ..Payment::default()
        },
    )
    .unwrap();
    assert!(is_tapped(&s, m));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(in_gy(&s, P0, &BEAR_CUB));
}

#[test]
fn magmatic_chasm_stops_creatures_without_flying_blocking() {
    let flyer = CardDefinition::creature(OracleId::new("test-flyer"), "Flyer", "{1}", &[], 1, 1)
        .with_keywords(&[Keyword::Flying]);
    let s = Scenario::new()
        .hand(P0, &[MAGMATIC_CHASM])
        .battlefield(P0, &[HULKING_DEVIL])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, flyer)
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let devil = bf(&s, P0, &HULKING_DEVIL);
    let bear = bf(&s, P1, &BEAR_CUB);
    let fl = s.find_on_battlefield_named(P1, "Flyer").unwrap();
    let s = resolve_top(&cast(&s, P0, &MAGMATIC_CHASM, vec![], Payment::from_pool()));
    let s = to_attackers(&s);
    let s = advance_until(&attack(&s, P0, &[devil], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!may_block(&s, bear, devil), "no flying: can't block");
    assert!(may_block(&s, fl, devil), "flying can");
}

#[test]
fn malevolent_whispers_steals_untaps_pumps_and_gives_haste() {
    let s = Scenario::new()
        .hand(P0, &[MALEVOLENT_WHISPERS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(is_tapped(&s, bear));
    let s = resolve_top(&cast(
        &s,
        P0,
        &MALEVOLENT_WHISPERS,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!is_tapped(&s, bear));
    assert_eq!(s.power(bear), Some(4));
    assert!(s.has_keyword(bear, Keyword::Haste));
    // Control returns at end of turn.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn malevolent_whispers_madness() {
    let sc = Scenario::new()
        .hand(P0, &[MALEVOLENT_WHISPERS])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4);
    let s = discard_for_madness(sc, &MALEVOLENT_WHISPERS);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = cast_madness(&s, vec![obj(bear)], None);
    let s = resolve_all(&s);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

#[test]
fn pyre_hound_grows_on_instants_and_sorceries_only() {
    let s = Scenario::new()
        .battlefield(P0, &[PYRE_HOUND])
        .hand(P0, &[LIGHTNING_BOLT, HULKING_DEVIL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let h = bf(&s, P0, &PYRE_HOUND);
    let counters = |s: &GameState| s.object(h).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert!(s.has_keyword(h, Keyword::Trample));
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &HULKING_DEVIL,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(counters(&s), 0, "a creature spell");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the cast trigger above the Bolt");
    let s = resolve_all(&s);
    assert_eq!(counters(&s), 1);
    assert_eq!(s.power(h), Some(3));
}

#[test]
fn ravenous_bloodseeker_discards_for_plus_two_minus_two() {
    let s = Scenario::new()
        .battlefield(P0, &[RAVENOUS_BLOODSEEKER])
        .hand(P0, &[ISLAND, ISLAND])
        .build();
    let b = bf(&s, P0, &RAVENOUS_BLOODSEEKER);
    let i = ability_index(&s, b, "Discard a card");
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Discard(id)],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, b, i, vec![], pay(island)).unwrap());
    assert_eq!((s.power(b), s.toughness(b)), (Some(3), Some(1)));
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    let s = resolve_top(&activate(&s, P0, b, i, vec![], pay(island)).unwrap());
    let s = act(&s, GameAction::pass(P0));
    assert!(in_gy(&s, P0, &RAVENOUS_BLOODSEEKER), "5/-1 dies");
}

#[test]
fn rush_of_adrenaline_pumps_and_tramples() {
    let s = Scenario::new()
        .hand(P0, &[RUSH_OF_ADRENALINE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &RUSH_OF_ADRENALINE,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(3)));
    assert!(s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn sanguinary_mage_has_prowess() {
    let s = Scenario::new()
        .battlefield(P0, &[SANGUINARY_MAGE])
        .hand(P0, &[LIGHTNING_BOLT, HULKING_DEVIL])
        .mana(P0, ManaType::Red, 5)
        .build();
    let m = bf(&s, P0, &SANGUINARY_MAGE);
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &HULKING_DEVIL,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.power(m), Some(1), "a creature spell");
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_all(&s);
    assert_eq!((s.power(m), s.toughness(m)), (Some(2), Some(4)));
}

#[test]
fn scourge_wolf_has_double_strike_with_delirium() {
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[SCOURGE_WOLF])
            .graveyard(P0, yard)
            .build()
    };
    let s = with(&[LIGHTNING_BOLT, BEAR_CUB, MOUNTAIN, BURN_FROM_WITHIN]);
    let w = bf(&s, P0, &SCOURGE_WOLF);
    assert!(s.has_keyword(w, Keyword::FirstStrike));
    assert!(s.has_keyword(w, Keyword::DoubleStrike));
    let s = with(&[LIGHTNING_BOLT, BEAR_CUB, MOUNTAIN]);
    let w = bf(&s, P0, &SCOURGE_WOLF);
    assert!(s.has_keyword(w, Keyword::FirstStrike));
    assert!(!s.has_keyword(w, Keyword::DoubleStrike));
}

#[test]
fn senseless_rage_gives_plus_two_plus_two_and_has_madness() {
    let s = Scenario::new()
        .hand(P0, &[SENSELESS_RAGE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SENSELESS_RAGE,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let sc = Scenario::new()
        .hand(P0, &[SENSELESS_RAGE])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2);
    let s = discard_for_madness(sc, &SENSELESS_RAGE);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&cast_madness(&s, vec![obj(bear)], None));
    assert_eq!(s.power(bear), Some(4));
}

#[test]
fn sin_prodder_opponent_chooses_damage_or_card() {
    let start = || {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SIN_PRODDER])
            .library(P0, &[HULKING_DEVIL, ISLAND])
            .unknown_library(P1, 5)
            .build()
    };
    let upkeep = |s: &GameState| {
        resolve_top(&advance_until(s, |s| {
            s.turn.step == Step::Upkeep && !s.stack.is_empty()
        }))
    };
    // The opponent has it go to the graveyard: damage equal to its mana value.
    let s = upkeep(&start());
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = resolve_all(&option(&s, P1, 0));
    assert!(in_gy(&s, P0, &HULKING_DEVIL));
    assert_eq!(life(&s, P1), 16);
    // Otherwise it goes to the hand.
    let s = upkeep(&start());
    let s = resolve_all(&option(&s, P1, 1));
    assert!(s.find_in_hand(P0, &HULKING_DEVIL).is_some());
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn skin_invasion_forces_attacks_and_returns_as_skin_shedder() {
    let s = Scenario::new()
        .hand(P0, &[SKIN_INVASION_SKIN_SHEDDER, LIGHTNING_BOLT])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKIN_INVASION_SKIN_SHEDDER,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    // It has to attack: declaring no attackers is refused.
    let d = to_attackers(&s);
    assert!(
        apply(
            &d,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // It dies: the Aura returns transformed.
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Red, 1);
    let s = bolt(&s, P0, obj(bear));
    let s = resolve_all(&s);
    let shedder = s
        .find_on_battlefield_named(P0, "Skin Shedder")
        .expect("Skin Shedder");
    assert_eq!((s.power(shedder), s.toughness(shedder)), (Some(3), Some(4)));
}

#[test]
fn spiteful_motives_flashes_in_for_plus_three_and_first_strike() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[SPITEFUL_MOTIVES])
        .battlefield(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SPITEFUL_MOTIVES,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(5), Some(2)));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
}

#[test]
fn stensia_masquerade_grants_first_strike_and_grows_vampires() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[STENSIA_MASQUERADE, BLOODMAD_VAMPIRE, BEAR_CUB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let v = bf(&s, P0, &BLOODMAD_VAMPIRE);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(!s.has_keyword(v, Keyword::FirstStrike), "not attacking");
    let s = attack(&s, P0, &[v, bear], P1);
    assert!(s.has_keyword(v, Keyword::FirstStrike));
    assert!(s.has_keyword(bear, Keyword::FirstStrike));
    // The first-strike damage step triggers the Vampire's abilities.
    let s = advance_until(&s, |s| !s.stack.is_empty());
    let s = resolve_all(&s);
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    // Its own counter and Masquerade's; the Bear gets none.
    assert_eq!(counters(v), 2);
    assert_eq!(counters(bear), 0);
}

#[test]
fn stensia_masquerade_madness() {
    let sc = Scenario::new()
        .hand(P0, &[STENSIA_MASQUERADE])
        .mana(P0, ManaType::Red, 3);
    let s = discard_for_madness(sc, &STENSIA_MASQUERADE);
    let s = resolve_all(&cast_madness(&s, vec![], None));
    assert!(s.find_on_battlefield(P0, &STENSIA_MASQUERADE).is_some());
}

#[test]
fn structural_distortion_exiles_a_land_and_hurts_its_controller() {
    let s = Scenario::new()
        .hand(P0, &[STRUCTURAL_DISTORTION])
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[ISLAND, BEAR_CUB])
        .mana(P0, ManaType::Red, 8)
        .build();
    let island = bf(&s, P1, &ISLAND);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &STRUCTURAL_DISTORTION,
            vec![obj(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature isn't an artifact or land"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &STRUCTURAL_DISTORTION,
        vec![obj(island)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn ulrichs_kindred_protects_attacking_wolves_and_werewolves() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                ULRICHS_KINDRED,
                HOWLPACK_WOLF,
                CONVICTED_KILLER_BRANDED_HOWLER,
                BEAR_CUB,
            ],
        )
        .mana(P0, ManaType::Green, 12)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let k = bf(&s, P0, &ULRICHS_KINDRED);
    let wolf = bf(&s, P0, &HOWLPACK_WOLF);
    let killer = bf(&s, P0, &CONVICTED_KILLER_BRANDED_HOWLER);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(k, Keyword::Trample));
    let i = ability_index(&s, k, "indestructible");
    let try_it =
        |s: &GameState, t: ObjectId| activate(s, P0, k, i, vec![obj(t)], Payment::from_pool());
    assert!(try_it(&s, wolf).is_err(), "not attacking");
    let s = attack(&s, P0, &[wolf, killer, bear], P1);
    assert!(try_it(&s, bear).is_err(), "a Bear isn't a Wolf");
    let s = resolve_top(&try_it(&s, wolf).unwrap());
    assert!(s.has_keyword(wolf, Keyword::Indestructible));
    let s = resolve_top(&try_it(&s, killer).unwrap());
    assert!(s.has_keyword(killer, Keyword::Indestructible));
}

#[test]
fn vessel_of_volatility_sacrifices_for_four_red() {
    let s = Scenario::new()
        .battlefield(P0, &[VESSEL_OF_VOLATILITY])
        .mana(P0, ManaType::Red, 2)
        .build();
    let v = bf(&s, P0, &VESSEL_OF_VOLATILITY);
    let s = activate(&s, P0, v, 0, vec![], Payment::from_pool()).unwrap();
    assert!(in_gy(&s, P0, &VESSEL_OF_VOLATILITY));
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 4);
    assert_eq!(s.player(P0).mana_pool.total(), 4);
}

#[test]
fn village_messenger_transforms_and_back() {
    check_werewolf(&VILLAGE_MESSENGER_MOONRISE_INTRUDER, 1, 2);
    let s = Scenario::new()
        .battlefield(P0, &[VILLAGE_MESSENGER_MOONRISE_INTRUDER])
        .battlefield_transformed(P0, &[VILLAGE_MESSENGER_MOONRISE_INTRUDER])
        .build();
    let ids = s.find_all_on_battlefield(P0, &VILLAGE_MESSENGER_MOONRISE_INTRUDER);
    assert!(s.has_keyword(ids[0], Keyword::Haste) ^ s.has_keyword(ids[1], Keyword::Haste));
    assert!(s.has_keyword(ids[0], Keyword::Menace) ^ s.has_keyword(ids[1], Keyword::Menace));
}

#[test]
fn voldaren_duelist_stops_a_creature_blocking() {
    let s = Scenario::new()
        .hand(P0, &[VOLDAREN_DUELIST])
        .battlefield(P1, &[BEAR_CUB, HULKING_DEVIL])
        .mana(P0, ManaType::Red, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let devil = bf(&s, P1, &HULKING_DEVIL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &VOLDAREN_DUELIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![obj(bear)]);
    let s = resolve_top(&s);
    let d = bf(&s, P0, &VOLDAREN_DUELIST);
    assert!(s.has_keyword(d, Keyword::Haste));
    let s = to_attackers(&s);
    let s = advance_until(&attack(&s, P0, &[d], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!may_block(&s, bear, d));
    assert!(may_block(&s, devil, d));
}

#[test]
fn arlinn_kord_front_pumps_then_makes_a_wolf_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON, BEAR_CUB])
        .build();
    let a = bf(&s, P0, &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, a, "+1:");
    let s2 = resolve_top(&activate(&s, P0, a, i, vec![obj(bear)], Payment::default()).unwrap());
    assert_eq!((s2.power(bear), s2.toughness(bear)), (Some(4), Some(4)));
    assert!(s2.has_keyword(bear, Keyword::Vigilance) && s2.has_keyword(bear, Keyword::Haste));
    // Up to one: no target is allowed.
    let s3 = activate(&s, P0, a, i, vec![Target::Unchosen], Payment::default()).unwrap();
    let _ = resolve_top(&s3);
    // 0: a Wolf, then transform.
    let z = ability_index(&s, a, "0:");
    let s = resolve_top(&activate(&s, P0, a, z, vec![], Payment::default()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Wolf Token").len(), 1);
    assert!(
        s.find_on_battlefield_named(P0, "Arlinn, Embraced by the Moon")
            .is_some(),
        "transformed"
    );
}

#[test]
fn arlinn_embraced_by_the_moon_pumps_the_team() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON])
        .counters(
            P0,
            &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON,
            CounterKind::Loyalty,
            3,
        )
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let a = bf(&s, P0, &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON);
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let i = ability_index(&s, a, "+1:");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert_eq!((s.power(mine), s.toughness(mine)), (Some(3), Some(3)));
    assert!(s.has_keyword(mine, Keyword::Trample));
    assert_eq!(s.power(theirs), Some(2));
    assert!(!s.has_keyword(theirs, Keyword::Trample));
}

#[test]
fn arlinn_embraced_by_the_moon_shocks_and_transforms_back() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON])
        .counters(
            P0,
            &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON,
            CounterKind::Loyalty,
            3,
        )
        .build();
    let a = bf(&s, P0, &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON);
    let i = ability_index(&s, a, "−1:");
    let s =
        resolve_top(&activate(&s, P0, a, i, vec![Target::Player(P1)], Payment::default()).unwrap());
    assert_eq!(life(&s, P1), 17);
    assert!(
        s.find_on_battlefield_named(P0, "Arlinn Kord").is_some(),
        "back to the front face"
    );
}

#[test]
fn arlinn_embraced_by_the_moon_emblem_gives_haste_and_tap_damage() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON])
        .battlefield(P0, &[HULKING_DEVIL])
        .counters(
            P0,
            &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON,
            CounterKind::Loyalty,
            6,
        )
        .build();
    let a = bf(&s, P0, &ARLINN_KORD_ARLINN_EMBRACED_BY_THE_MOON);
    let devil = bf(&s, P0, &HULKING_DEVIL);
    let i = ability_index(&s, a, "−6:");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::default()).unwrap());
    assert!(s.has_keyword(devil, Keyword::Haste));
    let j = ability_index(&s, devil, "deals damage equal to its power");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            devil,
            j,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 15);
}

#[test]
fn flameblade_angel_ignores_your_own_sources() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMEBLADE_ANGEL])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert!(s.stack.is_empty());
    assert!(s.pending.is_none());
    assert_eq!(life(&s, P1), 20);
}

/// Wolf of Devil's Breach: attacking, pay {1}{R} and discard a card; the
/// target is dealt damage equal to the discarded card's mana value
/// (Siege Wurm: 7). Declining deals nothing.
#[test]
fn wolf_of_devils_breach_deals_the_discarded_cards_mana_value() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WOLF_OF_DEVILS_BREACH])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[SIEGE_WURM])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wolf = bf(&s, P0, &WOLF_OF_DEVILS_BREACH);
    let theirs = bf(&s, P1, &SIEGE_WURM);
    let s = attack(&s, P0, &[wolf], P1);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(theirs)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let card = s.find_in_hand(P0, &SIEGE_WURM).unwrap();
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::from_pool()
        }),
    );
    assert!(in_gy(&paid, P0, &SIEGE_WURM), "discarded");
    assert!(in_gy(&paid, P1, &SIEGE_WURM), "7 damage to the 7/7");
    let declined = pay(&s, P0, None);
    assert_eq!(damage_on(&declined, theirs), 0);
}

/// Falkenrath Gorger: a Vampire creature card discarded from your hand has
/// madness for its mana cost; a non-Vampire doesn't.
#[test]
fn falkenrath_gorger_grants_madness_to_vampires() {
    let s = Scenario::new()
        .battlefield(P0, &[FALKENRATH_GORGER])
        .hand(P0, &[BLOODMAD_VAMPIRE, GRIZZLY_BEARS])
        .build();
    let vampire = s.find_in_hand(P0, &BLOODMAD_VAMPIRE).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let has_madness = |id: ObjectId| {
        s.characteristics(id)
            .unwrap()
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Madness(_)))
    };
    // Bloodmad Vampire has its own madness too; the granted one is the
    // mana-cost one.
    assert!(
        s.characteristics(vampire)
            .unwrap()
            .abilities
            .iter()
            .any(|a| *a == Ability::madness_equal_to_mana_cost())
    );
    assert!(has_madness(vampire));
    assert!(!has_madness(bears));
}

/// Harness the Storm: casting an instant from hand lets you cast a copy of
/// it with the same name from your graveyard, paying its cost.
#[test]
fn harness_the_storm_recasts_a_namesake() {
    let s = Scenario::new()
        .battlefield(P0, &[HARNESS_THE_STORM])
        .hand(P0, &[LIGHTNING_BOLT])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let in_gy = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Object(in_gy)])
    } else {
        s
    };
    assert_eq!(s.stack.len(), 2, "the Bolt and the trigger");
    let s = resolve_top(&s);
    let offer = queries::pending_cast(&s).expect("a cast is offered");
    let _ = offer;
    let s = cast_from(
        &s,
        P0,
        in_gy,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = s;
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    assert_eq!(s.player(P1).life, 14);
}

/// Avacyn's Judgment: "2 damage divided as you choose among any number of
/// targets". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: it may be cast with no targets.
#[test]
fn avacyns_judgment_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[AVACYNS_JUDGMENT])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AVACYNS_JUDGMENT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &AVACYNS_JUDGMENT).is_some(),
        "it resolved"
    );
    assert_eq!((life(&s, P1), damage_on(&s, bear)), (20, 0));
}

/// Falkenrath Gorger gives a Vampire card with madness of its own another
/// madness ability: its owner chooses which one discards it (616.1), and it's
/// cast for that one's cost.
#[test]
fn falkenrath_gorger_and_a_card_with_madness_of_its_own() {
    // Bloodmad Vampire: {2}{R}, madness {1}{R}.
    let offers = |which: usize| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[FALKENRATH_GORGER])
            .hand(P0, &[BLOODMAD_VAMPIRE])
            .permanent(P0, discarder())
            .build();
        let card = s.find_in_hand(P0, &BLOODMAD_VAMPIRE).unwrap();
        let source = s.find_on_battlefield_named(P0, "Discarder").unwrap();
        let discard = Payment {
            additional: vec![AdditionalCost::Discard(card)],
            ..Payment::default()
        };
        // Rule 616.1: which of the two exiles it is the player's choice.
        let order = ReplacementOrder {
            choice: 0,
            order: vec![which, 1 - which],
        };
        let discard = GameAction::activate(P0, source, 0).payment(discard);
        let s = resolve_top(&act(&s, discard.build().replacement_order(vec![order])));
        let before = s.player(P0).mana_pool.total();
        let s = cast_madness(&s, vec![], None);
        before - s.player(P0).mana_pool.total()
    };
    let mut spent = [offers(0), offers(1)];
    spent.sort();
    assert_eq!(spent, [2, 3]);
}
