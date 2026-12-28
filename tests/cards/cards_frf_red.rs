//! Behaviour tests for the red Fate Reforged (FRF) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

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

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

// ----- Alesha, Who Smiles at Death -----------------------------------------

fn alesha_attack(extra: &[OracleId], mana: u32) -> (GameState, ObjectId) {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ALESHA_WHO_SMILES_AT_DEATH])
        .graveyard(P0, extra)
        .mana(P0, ManaType::Black, mana)
        .build();
    let alesha = bf(&s, P0, &ALESHA_WHO_SMILES_AT_DEATH);
    (s, alesha)
}

#[test]
fn alesha_returns_a_small_creature_tapped_and_attacking_when_you_pay() {
    let (s, alesha) = alesha_attack(&[GRIZZLY_BEARS, HILL_GIANT], 2);
    assert!(s.has_keyword(alesha, Keyword::FirstStrike));
    let s = attack(&s, P0, &[alesha], P1);
    // Hill Giant (power 3) isn't a legal target; the Bears (power 2) is.
    let giant = s.find_in_graveyard(P0, &HILL_GIANT).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(giant)],
                },
                &ApplyFlags::NONE
            )
            .is_err()
        );
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let id = bf(&s, P0, &GRIZZLY_BEARS);
    let o = s.object(id).unwrap();
    assert!(o.tapped);
    assert!(o.is_attacking(), "it's attacking");
    assert!(in_gy(&s, P0, &HILL_GIANT));
}

#[test]
fn alesha_returns_nothing_when_you_decline_to_pay() {
    let (s, alesha) = alesha_attack(&[GRIZZLY_BEARS], 2);
    let s = attack(&s, P0, &[alesha], P1);
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![obj(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert!(in_gy(&s, P0, &GRIZZLY_BEARS));
}

// ----- Arcbond ------------------------------------------------------------

#[test]
fn arcbond_redirects_damage_to_each_other_creature_and_player() {
    let s = Scenario::new()
        .hand(P0, &[ARCBOND, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCBOND,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    // Damage to the angel: 2 to each other creature and each player.
    let s = cast(&s, P0, &SHOCK, vec![obj(angel)], Payment::from_pool());
    let s = settle(&s);
    let s = settle(&s);
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert!(in_gy(&s, P0, &GRIZZLY_BEARS), "2 damage kills the bear");
    assert!(in_gy(&s, P1, &BEAR_CUB));
    assert_eq!((s.player(P0).life, s.player(P1).life), (18, 18));
    assert!(on_bf(&s, P1, &SERRA_ANGEL));
    let _ = (bears, cub);
}

#[test]
fn arcbond_ignores_damage_to_other_creatures() {
    let s = Scenario::new()
        .hand(P0, &[ARCBOND, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCBOND,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let s = cast(&s, P0, &SHOCK, vec![obj(angel)], Payment::from_pool());
    let s = settle(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 20));
    assert!(on_bf(&s, P0, &GRIZZLY_BEARS));
}

/// Its damage is dealt at once (rule 120.3): sent to the creature itself by
/// Gideon's Sacrifice, it triggers once, for all of it.
#[test]
fn arcbond_deals_its_damage_at_once() {
    let s = Scenario::new()
        .hand(P0, &[ARCBOND, GIDEONS_SACRIFICE, SHOCK])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS, BEAR_CUB])
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARCBOND,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &GIDEONS_SACRIFICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![angel]);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    // 2 to each other creature and each player: 6 to the angel, 2 to the opponent.
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 18));
    assert_eq!(s.stack.len(), 1, "one ability for all 6");
    let s = resolve_top(&s);
    assert_eq!((s.player(P0).life, s.player(P1).life), (14, 12));
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn target_if_asked(s: &GameState, p: PlayerId, targets: Vec<Target>) -> GameState {
    if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, p, targets)
    } else {
        s.clone()
    }
}

#[test]
fn bathe_in_dragonfire_deals_four_to_a_creature() {
    let s = Scenario::new()
        .hand(P0, &[BATHE_IN_DRAGONFIRE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BATHE_IN_DRAGONFIRE,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
}

#[test]
fn bloodfire_enforcers_need_an_instant_and_a_sorcery_in_the_graveyard() {
    for (yard, active) in [
        (vec![], false),
        (vec![SHOCK], false),
        (vec![SHOCK, SHOCK], false),
        (vec![SHOCK, BATHE_IN_DRAGONFIRE], true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[BLOODFIRE_ENFORCERS])
            .graveyard(P0, &yard)
            .build();
        let id = bf(&s, P0, &BLOODFIRE_ENFORCERS);
        assert_eq!(s.has_keyword(id, Keyword::FirstStrike), active);
        assert_eq!(s.has_keyword(id, Keyword::Trample), active);
    }
}

#[test]
fn break_through_the_line_gives_haste_and_unblockable_to_a_small_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BREAK_THROUGH_THE_LINE, GRIZZLY_BEARS, HILL_GIANT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let src = bf(&s, P0, &BREAK_THROUGH_THE_LINE);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P0, &HILL_GIANT);
    let i = ability_index(&s, src, "can't be blocked");
    assert!(
        activate(&s, P0, src, i, vec![obj(giant)], Payment::from_pool()).is_err(),
        "power 3"
    );
    let s = resolve_top(&activate(&s, P0, src, i, vec![obj(bears)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(bears, Keyword::Haste));
    assert!(s.cant_be_blocked(bears));
}

#[test]
fn collateral_damage_sacrifices_a_creature_for_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[COLLATERAL_DAMAGE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &COLLATERAL_DAMAGE,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err(),
        "the sacrifice must be paid"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &COLLATERAL_DAMAGE,
        vec![Target::Player(P1)],
        Payment {
            additional: vec![AdditionalCost::Sacrifice(bears)],
            ..Payment::from_pool()
        },
    ));
    assert!(in_gy(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn defiant_ogre_grows_or_destroys_an_artifact() {
    let s = Scenario::new()
        .hand(P0, &[DEFIANT_OGRE])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &DEFIANT_OGRE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = settle(&s);
    let id = bf(&s, P0, &DEFIANT_OGRE);
    assert_eq!(counters(&s, id), 1);
    assert_eq!(stats(&s, id), (Some(4), Some(6)));
}

#[test]
fn dragonrage_adds_red_for_each_attacker_and_pumps_for_red() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .hand(P0, &[DRAGONRAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let a = bf(&s, P0, &GRIZZLY_BEARS);
    let b = bf(&s, P0, &BEAR_CUB);
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = attack(&s, P0, &[a, b], P1);
    let s = resolve_top(&cast(&s, P0, &DRAGONRAGE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.total(), 2, "one R per attacker");
    let i = ability_index(&s, a, "gets +1/+0");
    let s = resolve_top(&activate(&s, P0, a, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(a), Some(3));
    // A creature that isn't attacking doesn't get the ability.
    assert!(
        s.abilities_of(giant)
            .iter()
            .all(|x| !matches!(x, Ability::Activated(_)))
    );
}

#[test]
fn fierce_invocation_manifests_with_two_counters() {
    let s = Scenario::new()
        .hand(P0, &[FIERCE_INVOCATION])
        .library(P0, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FIERCE_INVOCATION,
        vec![],
        Payment::from_pool(),
    ));
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(counters(&s, id), 2);
    assert_eq!(stats(&s, id), (Some(4), Some(4)));
}

#[test]
fn friendly_fire_deals_the_revealed_cards_mana_value_to_both() {
    let s = Scenario::new()
        .hand(P0, &[FRIENDLY_FIRE])
        .hand(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRIENDLY_FIRE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    // Serra Angel has mana value 5.
    assert!(in_gy(&s, P1, &HILL_GIANT));
    assert_eq!(life(&s, P1), 15);
}

#[test]
fn friendly_fire_with_an_empty_hand_deals_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FRIENDLY_FIRE])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRIENDLY_FIRE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &HILL_GIANT));
    assert_eq!(life(&s, P1), 20);
}

#[test]
fn gore_swine_is_a_four_one() {
    let s = Scenario::new().battlefield(P0, &[GORE_SWINE]).build();
    assert_eq!(stats(&s, bf(&s, P0, &GORE_SWINE)), (Some(4), Some(1)));
}

#[test]
fn humble_defector_draws_two_and_gives_itself_to_an_opponent() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMBLE_DEFECTOR])
        .unknown_library(P0, 5)
        .build();
    let id = bf(&s, P0, &HUMBLE_DEFECTOR);
    let i = ability_index(&s, id, "Draw two");
    let s = target_if_asked(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
        P0,
        vec![Target::Player(P1)],
    );
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(s.object(id).unwrap().controller, P1);
}

#[test]
fn humble_defector_only_works_on_your_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMBLE_DEFECTOR])
        .active_player(P1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let id = bf(&s, P0, &HUMBLE_DEFECTOR);
    let i = ability_index(&s, id, "Draw two");
    let mut s = s;
    s.priority = Some(P0);
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn hungering_yeti_has_flash_with_a_green_or_blue_permanent() {
    for (permanent, flash) in [(None, false), (Some(GRIZZLY_BEARS), true)] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .hand(P0, &[HUNGERING_YETI])
            .mana(P0, ManaType::Red, 5);
        if let Some(p) = permanent {
            sc = sc.battlefield(P0, &[p]);
        }
        let s = sc.build();
        let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
        assert_eq!(
            try_cast(&s, P0, &HUNGERING_YETI, vec![], Payment::from_pool()).is_ok(),
            flash
        );
    }
}

#[test]
fn lightning_shrieker_is_shuffled_away_at_the_end_step() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_SHRIEKER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_SHRIEKER,
        vec![],
        Payment::from_pool(),
    ));
    let id = bf(&s, P0, &LIGHTNING_SHRIEKER);
    assert_eq!(stats(&s, id), (Some(5), Some(5)));
    for k in [Keyword::Flying, Keyword::Trample, Keyword::Haste] {
        assert!(s.has_keyword(id, k));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(!on_bf(&s, P0, &LIGHTNING_SHRIEKER));
    assert_eq!(s.player(P0).library.len(), 6, "back in the library");
}

#[test]
fn mardu_runemark_gives_plus_two_and_first_strike_with_a_white_or_black_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MARDU_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(4), Some(4)));
    assert!(!s.has_keyword(bears, Keyword::FirstStrike));
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SERRA_ANGEL])
        .attached(P0, &MARDU_RUNEMARK, P0, &GRIZZLY_BEARS)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &GRIZZLY_BEARS), Keyword::FirstStrike));
}

#[test]
fn mob_rule_high_power_mode_takes_only_power_four_or_more() {
    let s = Scenario::new()
        .hand(P0, &[MOB_RULE])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MOB_RULE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(on_bf(&s, P0, &SERRA_ANGEL));
    assert!(on_bf(&s, P1, &HILL_GIANT));
}

#[test]
fn mob_rule_low_power_mode_takes_only_power_three_or_less() {
    let s = Scenario::new()
        .hand(P0, &[MOB_RULE])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MOB_RULE,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert!(on_bf(&s, P0, &HILL_GIANT));
    assert!(on_bf(&s, P1, &SERRA_ANGEL));
}

fn to_my_next_upkeep(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.number == 3 && (!s.stack.is_empty() || s.pending.is_some())
    })
}

#[test]
fn outpost_siege_khans_exiles_the_top_card_each_upkeep_to_play() {
    let s = Scenario::new()
        .hand(P0, &[OUTPOST_SIEGE])
        .library(P0, &[SHOCK, FOREST, FOREST])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &OUTPOST_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 0);
    let s = to_my_next_upkeep(&s);
    let s = settle(&s);
    // The draw step will draw too; the exiled card is the top one.
    assert!(!s.exile.is_empty());
}

#[test]
fn outpost_siege_dragons_pings_when_a_creature_you_control_leaves() {
    let s = Scenario::new()
        .hand(P0, &[OUTPOST_SIEGE, SHOCK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &OUTPOST_SIEGE, vec![], Payment::from_pool()));
    let s = option(&s, P0, 1);
    let s = cast(&s, P0, &SHOCK, vec![obj(bears)], Payment::from_pool());
    let s = settle(&s);
    let s = target_if_asked(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 19);
}

#[test]
fn shaman_of_the_great_hunt_grows_creatures_that_connect() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHAMAN_OF_THE_GREAT_HUNT, GRIZZLY_BEARS])
        .build();
    let shaman = bf(&s, P0, &SHAMAN_OF_THE_GREAT_HUNT);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(shaman, Keyword::Haste));
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(counters(&s, bears), 1);
    assert_eq!(counters(&s, shaman), 0);
}

#[test]
fn shockmaw_dragon_pings_their_creatures_when_it_connects() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SHOCKMAW_DRAGON, GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .build();
    let dragon = bf(&s, P0, &SHOCKMAW_DRAGON);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = attack(&s, P0, &[dragon], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16);
    assert_eq!(s.object(cub).unwrap().damage, 1);
    assert_eq!(s.object(bf(&s, P0, &GRIZZLY_BEARS)).unwrap().damage, 0);
}

#[test]
fn smoldering_efreet_deals_two_to_you_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SMOLDERING_EFREET])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let id = bf(&s, P0, &SMOLDERING_EFREET);
    let s = settle(&cast(&s, P0, &SHOCK, vec![obj(id)], Payment::from_pool()));
    assert!(in_gy(&s, P0, &SMOLDERING_EFREET));
    assert_eq!(life(&s, P0), 18);
}

#[test]
fn temur_battle_rage_adds_trample_only_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[TEMUR_BATTLE_RAGE])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 2);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &TEMUR_BATTLE_RAGE,
            vec![obj(bears)],
            Payment::from_pool(),
        ));
        assert!(s.has_keyword(bears, Keyword::DoubleStrike));
        assert_eq!(s.has_keyword(bears, Keyword::Trample), ferocious);
    }
}

#[test]
fn wild_slash_deals_two() {
    let s = Scenario::new()
        .hand(P0, &[WILD_SLASH])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WILD_SLASH,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(life(&s, P1), 18);
}

// ----- Rulings -------------------------------------------------------------

/// Ruling: only creatures attacking as Dragonrage resolves count, so casting
/// it before attackers are declared does nothing.
#[test]
fn dragonrage_before_attackers_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DRAGONRAGE])
        .mana(P0, ManaType::Red, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &DRAGONRAGE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.total(), 0);
    assert!(
        s.abilities_of(bears)
            .iter()
            .all(|a| !matches!(a, Ability::Activated(_)))
    );
}

/// Ruling: Friendly Fire reveals a card with no mana cost as mana value 0.
#[test]
fn friendly_fire_with_a_land_in_hand_deals_nothing() {
    let s = Scenario::new()
        .hand(P0, &[FRIENDLY_FIRE])
        .hand(P1, &[FOREST])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let giant = bf(&s, P1, &HILL_GIANT);
    let s = resolve_top(&cast(
        &s,
        P0,
        &FRIENDLY_FIRE,
        vec![obj(giant)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &HILL_GIANT));
    assert_eq!(life(&s, P1), 20);
}

/// Ruling: the ability resolves (you draw two) even if Humble Defector has
/// left the battlefield; the player just doesn't gain control of it.
#[test]
fn humble_defector_still_draws_if_it_left_in_response() {
    let s = Scenario::new()
        .battlefield(P0, &[HUMBLE_DEFECTOR])
        .hand(P1, &[SHOCK])
        .mana(P1, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let id = bf(&s, P0, &HUMBLE_DEFECTOR);
    let i = ability_index(&s, id, "Draw two");
    let s = activate(
        &s,
        P0,
        id,
        i,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    )
    .unwrap();
    let mut s = s;
    s.priority = Some(P1);
    let s = cast(&s, P1, &SHOCK, vec![obj(id)], Payment::from_pool());
    let s = settle(&s);
    assert!(in_gy(&s, P0, &HUMBLE_DEFECTOR));
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Ruling: Mob Rule untaps and gives haste to creatures you already control.
#[test]
fn mob_rule_also_untaps_creatures_you_already_control() {
    let s = Scenario::new()
        .hand(P0, &[MOB_RULE])
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::Red, 6)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = resolve_top(&cast_mode(
        &s,
        P0,
        &MOB_RULE,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    assert!(!s.object(angel).unwrap().tapped);
    assert!(s.has_keyword(angel, Keyword::Haste));
}

/// Rule 702.109a: casts `card` from hand for its dash cost out of `pool`; it
/// has haste and returns to its owner's hand at the beginning of the next
/// end step. Returns the state with it on the battlefield.
fn dash_check(card: &OracleId, pool: &[(ManaType, u32)]) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, std::slice::from_ref(card))
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5]);
    for (kind, n) in pool {
        sc = sc.mana(P0, *kind, *n);
    }
    let s = sc.build();
    let id = s.find_in_hand(P0, card).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, id, vec![], pay).unwrap());
    let perm = s
        .find_on_battlefield(P0, card)
        .expect("dashed onto the battlefield");
    assert!(s.has_keyword(perm, Keyword::Haste), "dashed: haste");
    let later = through_end_step(&s);
    assert!(later.find_on_battlefield(P0, card).is_none());
    assert!(later.find_in_hand(P0, card).is_some(), "returned to hand");
    s
}

/// Declares `attacker` (P0's) attacking P1 and resolves what triggered,
/// stopping at a decision.
fn attack_with(s: &GameState, attacker: ObjectId) -> GameState {
    let s = advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let mut s = attack(&s, P0, &[attacker], P1);
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Flamerush Rider: "Whenever this creature attacks, create a token that's
/// a copy of another target attacking creature and that's tapped and
/// attacking. Exile the token at end of combat. Dash {2}{R}{R}."
#[test]
fn flamerush_rider_copies_another_attacker_until_end_of_combat() {
    dash_check(
        &FLAMERUSH_RIDER,
        &[(ManaType::Red, 2), (ManaType::Colorless, 2)],
    );
    let s = Scenario::new()
        .battlefield(P0, &[FLAMERUSH_RIDER, HILL_GIANT])
        .build();
    let rider = s.find_on_battlefield(P0, &FLAMERUSH_RIDER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[rider, giant], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(giant)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let giants = s.find_all_on_battlefield(P0, &HILL_GIANT);
    assert_eq!(giants.len(), 2, "a token copy");
    let token = *giants.iter().find(|g| **g != giant).unwrap();
    assert!(s.object(token).unwrap().tapped);
    assert!(s.object(token).unwrap().is_attacking());
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.player(P1).life, 20 - 3 - 3 - 3);
    assert_eq!(
        s.find_all_on_battlefield(P0, &HILL_GIANT),
        vec![giant],
        "exiled at end of combat"
    );
}

/// Goblin Heelcutter: "Whenever this creature attacks, target creature
/// can't block this turn. Dash {2}{R}."
#[test]
fn goblin_heelcutter_stops_a_blocker() {
    dash_check(
        &GOBLIN_HEELCUTTER,
        &[(ManaType::Red, 1), (ManaType::Colorless, 2)],
    );
    let s = Scenario::new()
        .battlefield(P0, &[GOBLIN_HEELCUTTER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield(P0, &GOBLIN_HEELCUTTER).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[id], P1);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Object(bears)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = GameAction::declare_blockers(
        P1,
        vec![BlockDeclaration {
            blocker: bears,
            attacker: id,
        }],
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_err());
}

/// Mardu Scout: "Dash {1}{R}."
#[test]
fn mardu_scout_dashes() {
    dash_check(
        &MARDU_SCOUT,
        &[(ManaType::Red, 1), (ManaType::Colorless, 1)],
    );
}

/// Vaultbreaker: "Whenever this creature attacks, you may discard a card.
/// If you do, draw a card. Dash {2}{R}."
#[test]
fn vaultbreaker_rummages_on_attack() {
    dash_check(
        &VAULTBREAKER,
        &[(ManaType::Red, 1), (ManaType::Colorless, 2)],
    );
    let s = Scenario::new()
        .battlefield(P0, &[VAULTBREAKER])
        .hand(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P0, &[FOREST; 3])
        .build();
    let id = s.find_on_battlefield(P0, &VAULTBREAKER).unwrap();
    let s = attack_with(&s, id);
    // The card to discard (none declines).
    let m = s.find_in_hand(P0, &MOUNTAIN).unwrap();
    let s = choose(&s, P0, vec![m]);
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "drew");
    assert_eq!(s.player(P0).graveyard.len(), 1);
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
fn rageform_manifests_and_grants_double_strike() {
    form_check(&RAGEFORM, ManaType::Red, &[Keyword::DoubleStrike]);
}
