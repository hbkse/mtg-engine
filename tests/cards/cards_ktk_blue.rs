//! Behaviour tests for the blue Khans of Tarkir (KTK) cards: each test casts,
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

/// Ruling: it doesn't affect creatures that arrive afterwards.
#[test]
fn blinding_spray_shrinks_their_creatures_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[BLINDING_SPRAY])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(&s, P0, &BLINDING_SPRAY, vec![], Payment::from_pool()));
    assert_eq!(stats(&s, angel), (Some(0), Some(4)));
    assert_eq!(stats(&s, bears), (Some(2), Some(2)));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn blinding_spray_still_draws_with_no_opposing_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BLINDING_SPRAY])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Blue, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &BLINDING_SPRAY, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn clever_impersonator_copies_any_nonland_permanent_or_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CLEVER_IMPERSONATOR])
        .battlefield(P1, &[SERRA_ANGEL, FOREST, HARDENED_SCALES])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    let scales = bf(&s, P1, &HARDENED_SCALES);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEVER_IMPERSONATOR,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![scales]);
    assert!(on_bf(&s, P0, &HARDENED_SCALES), "an enchantment copy");
    let _ = angel;
}

#[test]
fn clever_impersonator_may_copy_nothing_and_die() {
    let s = Scenario::new()
        .hand(P0, &[CLEVER_IMPERSONATOR])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CLEVER_IMPERSONATOR,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![]);
    assert!(in_gy(&s, P0, &CLEVER_IMPERSONATOR));
}

/// Ruling: it can target a creature that's already tapped.
#[test]
fn crippling_chill_taps_stuns_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CRIPPLING_CHILL])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Blue, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CRIPPLING_CHILL,
        vec![obj(angel)],
        Payment::from_pool(),
    ));
    assert!(s.object(angel).unwrap().tapped);
    assert_eq!(s.player(P0).hand.len(), 1);
    // Through their next untap step it stays tapped.
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert!(s.object(angel).unwrap().tapped);
    // And it untaps the turn after.
    let s = advance_until(&s, |s| s.turn.number == 4 && s.turn.step == Step::Draw);
    assert!(!s.object(angel).unwrap().tapped);
}

#[test]
fn dig_through_time_delves_and_takes_two_of_seven() {
    let s = Scenario::new()
        .hand(P0, &[DIG_THROUGH_TIME])
        .graveyard(P0, &[FOREST; 6])
        .library(
            P0,
            &[
                SHOCK,
                FOREST,
                ISLAND,
                SWAMP,
                MOUNTAIN,
                PLAINS,
                GRIZZLY_BEARS,
                SERRA_ANGEL,
            ],
        )
        .mana(P0, ManaType::Blue, 2)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let s = resolve_top(&cast(&s, P0, &DIG_THROUGH_TIME, vec![], delving(yard)));
    let shock = find_in_library(&s, P0, &SHOCK).unwrap();
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![shock, bears]);
    assert_eq!(s.player(P0).hand.len(), 2);
    assert_eq!(
        s.player(P0).library.len(),
        6,
        "five unchosen, the eighth untouched"
    );
}

#[test]
fn embodiment_of_spring_fetches_a_basic_land_tapped() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBODIMENT_OF_SPRING])
        .library(P0, &[SHOCK, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let id = bf(&s, P0, &EMBODIMENT_OF_SPRING);
    assert_eq!(stats(&s, id), (Some(0), Some(3)));
    let i = ability_index(&s, id, "Search your library");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let forest = find_in_library(&s, P0, &FOREST).unwrap();
        choose(&s, P0, vec![forest])
    } else {
        s
    };
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert!(in_gy(&s, P0, &EMBODIMENT_OF_SPRING));
}

#[test]
fn force_away_bounces_and_loots_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[FORCE_AWAY, SHOCK])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Blue, 2);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&cast(
            &s,
            P0,
            &FORCE_AWAY,
            vec![obj(bears)],
            Payment::from_pool(),
        ));
        assert!(s.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
        assert_eq!(s.pending.is_some(), ferocious, "the optional loot is asked");
    }
}

#[test]
fn glacial_stalker_morphs_into_a_four_five() {
    let s = Scenario::new()
        .hand(P0, &[GLACIAL_STALKER])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let (s, id) = cast_face_down(&s, &GLACIAL_STALKER);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(4), Some(5)));
}

/// Ruling: it can target an already tapped creature; ferocious stops the untap.
#[test]
fn icy_blast_taps_x_creatures_and_ferocious_keeps_them_tapped() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[ICY_BLAST])
            .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Blue, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let a = bf(&s, P1, &GRIZZLY_BEARS);
        let b = bf(&s, P1, &BEAR_CUB);
        let giant = bf(&s, P1, &HILL_GIANT);
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &ICY_BLAST,
            vec![obj(a), obj(b)],
            2,
            Payment::from_pool(),
        ));
        assert!(s.object(a).unwrap().tapped && s.object(b).unwrap().tapped);
        assert!(!s.object(giant).unwrap().tapped);
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
        assert_eq!(s.object(a).unwrap().tapped, ferocious);
    }
}

#[test]
fn prowess_flyers_and_hexproof() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[JESKAI_WINDSCOUT, RIVERWHEEL_AERIALISTS, WHIRLWIND_ADEPT],
        )
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let scout = bf(&s, P0, &JESKAI_WINDSCOUT);
    let aerialists = bf(&s, P0, &RIVERWHEEL_AERIALISTS);
    let adept = bf(&s, P0, &WHIRLWIND_ADEPT);
    assert!(s.has_keyword(scout, Keyword::Flying) && s.has_keyword(aerialists, Keyword::Flying));
    assert!(s.has_keyword(adept, Keyword::Hexproof));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(stats(&s, scout), (Some(3), Some(2)));
    assert_eq!(stats(&s, aerialists), (Some(5), Some(6)));
    assert_eq!(stats(&s, adept), (Some(5), Some(3)));
}

/// Rulings: it may target a spell you control; the card may be cast free
/// for as long as it stays exiled.
#[test]
fn kheru_spellsnatcher_counters_exiles_and_lets_you_cast_it_free() {
    let s = Scenario::new()
        .hand(P0, &[KHERU_SPELLSNATCHER])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 9)
        .mana(P1, ManaType::Red, 1)
        .build();
    let (s, id) = cast_face_down(&s, &KHERU_SPELLSNATCHER);
    let mut s = s;
    s.priority = Some(P1);
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let shock = spell_at(&s, 0);
    // P0 turns it face up with the Shock on the stack.
    let mut s = s;
    s.priority = Some(P0);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(shock)]);
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20, "countered");
    let exiled_shock = exiled(&s, &SHOCK);
    let s =
        resolve_top(&cast_from(&s, P0, exiled_shock, vec![Target::Player(P1)], free()).unwrap());
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn mistfire_weaver_gives_hexproof_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[MISTFIRE_WEAVER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let (s, id) = cast_face_down(&s, &MISTFIRE_WEAVER);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = settle(&s);
    assert!(s.has_keyword(bears, Keyword::Hexproof));
    assert!(s.has_keyword(id, Keyword::Flying));
}

#[test]
fn monastery_flock_is_a_defender_flyer_that_morphs_for_one_blue() {
    let s = Scenario::new()
        .hand(P0, &[MONASTERY_FLOCK])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let (s, id) = cast_face_down(&s, &MONASTERY_FLOCK);
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::Defender) && s.has_keyword(id, Keyword::Flying));
    assert_eq!(stats(&s, id), (Some(0), Some(5)));
}

#[test]
fn mystic_of_the_hidden_way_can_not_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MYSTIC_OF_THE_HIDDEN_WAY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let mystic = bf(&s, P0, &MYSTIC_OF_THE_HIDDEN_WAY);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[mystic], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let r = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: bears,
                attacker: mystic,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(r.is_err());
}

/// Ruling: a spell that counters can target it but it isn't countered.
#[test]
fn pearl_lake_ancient_has_flash_and_can_not_be_countered() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .hand(P0, &[PEARL_LAKE_ANCIENT])
        .hand(P1, &[COUNTERSPELL])
        .mana(P0, ManaType::Blue, 7)
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = act(&s, GameAction::declare_attackers(P0, vec![]).build());
    let s = cast(&s, P0, &PEARL_LAKE_ANCIENT, vec![], Payment::from_pool());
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
    assert!(on_bf(&s, P0, &PEARL_LAKE_ANCIENT));
}

#[test]
fn pearl_lake_ancient_returns_itself_for_three_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[PEARL_LAKE_ANCIENT, FOREST, FOREST, FOREST, FOREST])
        .build();
    let id = bf(&s, P0, &PEARL_LAKE_ANCIENT);
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.oracle_id == Some(FOREST.clone()))
        .map(|o| o.id)
        .take(3)
        .collect();
    let i = ability_index(&s, id, "Return three lands");
    let payment = Payment {
        additional: lands.iter().map(|l| AdditionalCost::Return(*l)).collect(),
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, id, i, vec![], payment).unwrap());
    assert!(s.find_in_hand(P0, &PEARL_LAKE_ANCIENT).is_some());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Ruling: you decide whether to pay as the ability resolves.
#[test]
fn quiet_contemplation_taps_and_stuns_when_you_pay() {
    let s = Scenario::new()
        .battlefield(P0, &[QUIET_CONTEMPLATION])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, SHOCK])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    // Declining: nothing.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = target_if_asked(&s, P0, vec![obj(bears)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 16);
}

#[test]
fn scaldkin_flies_and_sacrifices_for_two_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SCALDKIN])
        .mana(P0, ManaType::Red, 3)
        .build();
    let id = bf(&s, P0, &SCALDKIN);
    assert!(s.has_keyword(id, Keyword::Flying));
    let i = ability_index(&s, id, "deals 2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(life(&s, P1), 18);
    assert!(in_gy(&s, P0, &SCALDKIN));
}

#[test]
fn scion_of_glaciers_trades_toughness_for_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SCION_OF_GLACIERS])
        .mana(P0, ManaType::Blue, 4)
        .build();
    let id = bf(&s, P0, &SCION_OF_GLACIERS);
    let i = ability_index(&s, id, "+1/-1");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, id), (Some(4), Some(3)));
}

#[test]
fn set_adrift_delves_and_puts_a_nonland_permanent_on_top() {
    let s = Scenario::new()
        .hand(P0, &[SET_ADRIFT])
        .graveyard(P0, &[FOREST; 5])
        .battlefield(P1, &[SERRA_ANGEL, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let yard = s.player(P0).graveyard.clone();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let forest = bf(&s, P1, &FOREST);
    assert!(
        try_cast(
            &s,
            P0,
            &SET_ADRIFT,
            vec![obj(forest)],
            delving(yard.clone())
        )
        .is_err()
    );
    let s = resolve_top(&cast(&s, P0, &SET_ADRIFT, vec![obj(angel)], delving(yard)));
    assert!(!on_bf(&s, P1, &SERRA_ANGEL));
    let top = s.player(P1).library[0];
    assert_eq!(
        s.object(top).unwrap().card.oracle_id,
        Some(SERRA_ANGEL.clone())
    );
}

/// Ruling: it can enchant an already tapped creature; only its controller
/// may activate the untap ability.
#[test]
fn singing_bell_strike_taps_and_keeps_the_creature_tapped_until_it_pays_six() {
    let s = Scenario::new()
        .hand(P0, &[SINGING_BELL_STRIKE])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 2)
        .mana(P1, ManaType::Green, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SINGING_BELL_STRIKE,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(s.object(bears).unwrap().tapped);
    let i = ability_index(&s, bears, "Untap this creature");
    let mut s = s;
    s.priority = Some(P0);
    assert!(
        activate(&s, P0, bears, i, vec![], Payment::from_pool()).is_err(),
        "only its controller"
    );
    s.priority = Some(P1);
    let s = resolve_top(&activate(&s, P1, bears, i, vec![], Payment::from_pool()).unwrap());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Ruling: ferocious gives only the upgraded effect.
#[test]
fn stubborn_denial_counters_unless_one_is_paid_or_always_with_ferocious() {
    for (ferocious, extra, countered) in [(false, 0u32, true), (false, 1, false), (true, 1, true)] {
        let mut sc = Scenario::new()
            .hand(P0, &[STUBBORN_DENIAL])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Blue, 1)
            .mana(P1, ManaType::Red, 1 + extra)
            .active_player(P1);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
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
            &STUBBORN_DENIAL,
            vec![obj(shock)],
            Payment::from_pool(),
        );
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
        assert_eq!(
            life(&s, P0) == 20,
            countered,
            "ferocious {ferocious}, extra {extra}"
        );
    }
}

#[test]
fn stubborn_denial_can_not_target_creature_spells() {
    let s = Scenario::new()
        .hand(P0, &[STUBBORN_DENIAL])
        .hand(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Green, 2)
        .active_player(P1)
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P0);
    assert!(
        try_cast(
            &s,
            P0,
            &STUBBORN_DENIAL,
            vec![obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

#[test]
fn taigams_scheming_surveils_five() {
    let s = Scenario::new()
        .hand(P0, &[TAIGAMS_SCHEMING])
        .library(P0, &[FOREST, ISLAND, SHOCK, SWAMP, MOUNTAIN, PLAINS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &TAIGAMS_SCHEMING,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P0, &ISLAND).unwrap();
    let s = choose(&s, P0, vec![forest, island]);
    let s = if s.pending.is_some() { keep_all(&s) } else { s };
    assert!(in_gy(&s, P0, &FOREST) && in_gy(&s, P0, &ISLAND));
}

/// Ruling: it doesn't matter whether Thousand Winds is tapped.
#[test]
fn thousand_winds_returns_all_other_tapped_creatures_when_turned_up() {
    let s = Scenario::new()
        .hand(P0, &[THOUSAND_WINDS])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[SERRA_ANGEL])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let (s, id) = cast_face_down(&s, &THOUSAND_WINDS);
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(on_bf(&s, P1, &BEAR_CUB), "untapped creatures stay");
    assert!(s.object(id).is_some() && s.has_keyword(id, Keyword::Flying));
}

#[test]
fn waterwhirl_returns_up_to_two_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WATERWHIRL])
        .battlefield(P1, &[GRIZZLY_BEARS, BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let a = bf(&s, P1, &GRIZZLY_BEARS);
    let b = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &WATERWHIRL,
        vec![obj(a), obj(b)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_hand(P1, &GRIZZLY_BEARS).is_some() && s.find_in_hand(P1, &BEAR_CUB).is_some()
    );
    assert!(on_bf(&s, P1, &HILL_GIANT));
}

#[test]
fn wetland_sambar_is_a_two_one() {
    let s = Scenario::new().battlefield(P0, &[WETLAND_SAMBAR]).build();
    assert_eq!(stats(&s, bf(&s, P0, &WETLAND_SAMBAR)), (Some(2), Some(1)));
}

/// Rules 702.37e, 701.20a: casts `card` face down for {3}, then turns it
/// face up by revealing the other copy in hand (which stays there); returns
/// the state and the permanent, its "turned face up" trigger pending.
fn turn_up_revealing_ktk_u(card: &OracleId, setup: Scenario) -> (GameState, ObjectId) {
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
fn dragons_eye_savants_turns_face_up_revealing_a_blue_card() {
    let (s, id) = turn_up_revealing_ktk_u(&DRAGONS_EYE_SAVANTS, Scenario::new().hand(P1, &[SHOCK]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = resolve_top(&s);
    assert_eq!((s.power(id), s.toughness(id)), (Some(0), Some(6)));
    assert!(s.stack.is_empty());
}
