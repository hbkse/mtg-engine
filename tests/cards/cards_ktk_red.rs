//! Behaviour tests for the red Khans of Tarkir (KTK) cards: each test casts,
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

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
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

// ----- Ainok Tracker, Canyon Lurkers --------------------------------------

#[test]
fn ainok_tracker_has_first_strike_and_morphs() {
    let s = Scenario::new()
        .hand(P0, &[AINOK_TRACKER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let (s, id) = cast_face_down(&s, &AINOK_TRACKER);
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let s = turn_up(&s, id);
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    assert_eq!(stats(&s, id), (Some(3), Some(3)));
}

#[test]
fn canyon_lurkers_morphs_into_a_five_two() {
    let s = Scenario::new()
        .hand(P0, &[CANYON_LURKERS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let (s, id) = cast_face_down(&s, &CANYON_LURKERS);
    let s = turn_up(&s, id);
    assert_eq!(stats(&s, id), (Some(5), Some(2)));
}

// ----- Arc Lightning ------------------------------------------------------

#[test]
fn arc_lightning_divides_three_damage() {
    let s = Scenario::new()
        .hand(P0, &[ARC_LIGHTNING])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Red, 3)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ARC_LIGHTNING,
        vec![obj(cub), obj(cub), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &BEAR_CUB), "two damage kills the cub");
    assert_eq!(life(&s, P1), 19);
    assert_eq!(s.object(angel).unwrap().damage, 0);
}

// ----- Arrow Storm --------------------------------------------------------

#[test]
fn arrow_storm_deals_four_or_five_with_raid() {
    for (attacked, damage) in [(false, 4), (true, 5)] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[ARROW_STORM])
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &ARROW_STORM,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        ));
        assert_eq!(life(&s, P1), 20 - damage);
    }
}

// ----- Ashcloud Phoenix ---------------------------------------------------

#[test]
fn ashcloud_phoenix_returns_face_down_when_it_dies_then_burns_everyone_face_up() {
    let s = Scenario::new()
        .battlefield(P0, &[ASHCLOUD_PHOENIX])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 7)
        .build();
    let phoenix = bf(&s, P0, &ASHCLOUD_PHOENIX);
    assert!(s.has_keyword(phoenix, Keyword::Flying));
    let s = settle(&cast(
        &s,
        P0,
        &SHOCK,
        vec![obj(phoenix)],
        Payment::from_pool(),
    ));
    assert!(!in_gy(&s, P0, &ASHCLOUD_PHOENIX), "it came back");
    let id = *s.battlefield.last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert_eq!(s.object(id).unwrap().controller, P0);
    // Turned face up for its morph cost {4}{R}{R}: 2 damage to each player.
    let s = turn_up(&s, id);
    let s = settle(&s);
    assert_eq!(stats(&s, id), (Some(4), Some(1)));
    assert_eq!((life(&s, P0), life(&s, P1)), (18, 18));
}

// ----- Barrage of Boulders ------------------------------------------------

#[test]
fn barrage_of_boulders_pings_their_creatures_and_ferocious_stops_blocking() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[BARRAGE_OF_BOULDERS])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .battlefield(P1, &[LLANOWAR_ELVES, BEAR_CUB])
            .mana(P0, ManaType::Red, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let mine = bf(&s, P0, &GRIZZLY_BEARS);
        let cub = bf(&s, P1, &BEAR_CUB);
        let s = resolve_top(&cast(
            &s,
            P0,
            &BARRAGE_OF_BOULDERS,
            vec![],
            Payment::from_pool(),
        ));
        assert!(!on_bf(&s, P1, &LLANOWAR_ELVES));
        assert_eq!(s.object(cub).unwrap().damage, 1);
        assert_eq!(
            s.object(mine).unwrap().damage,
            0,
            "only creatures you don't control"
        );
        assert_eq!(s.cant_block(cub), ferocious);
        assert_eq!(s.cant_block(mine), ferocious, "creatures can't block");
    }
}

// ----- Bloodfire Expert, Bloodfire Mentor, Dragon-Style Twins ----------------

#[test]
fn prowess_and_double_strike_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFIRE_EXPERT, DRAGON_STYLE_TWINS])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let expert = bf(&s, P0, &BLOODFIRE_EXPERT);
    let twins = bf(&s, P0, &DRAGON_STYLE_TWINS);
    assert!(s.has_keyword(twins, Keyword::DoubleStrike));
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(stats(&s, expert), (Some(4), Some(2)));
    assert_eq!(stats(&s, twins), (Some(4), Some(4)));
}

#[test]
fn bloodfire_mentor_loots_for_two_and_blue() {
    let s = Scenario::new()
        .battlefield(P0, &[BLOODFIRE_MENTOR])
        .hand(P0, &[SHOCK])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let mentor = bf(&s, P0, &BLOODFIRE_MENTOR);
    assert_eq!(stats(&s, mentor), (Some(0), Some(5)));
    let i = ability_index(&s, mentor, "Draw a card");
    let s = resolve_top(&activate(&s, P0, mentor, i, vec![], Payment::from_pool()).unwrap());
    let shock = s.find_in_hand(P0, &SHOCK).unwrap();
    let s = choose(&s, P0, vec![shock]);
    assert!(in_gy(&s, P0, &SHOCK));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

// ----- Bring Low, Burn Away, Crater's Claws, Swift Kick --------------------

#[test]
fn bring_low_deals_five_to_a_creature_with_a_plus_one_counter() {
    for counter in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[BRING_LOW])
            .battlefield(P1, &[SERRA_ANGEL])
            .mana(P0, ManaType::Red, 4);
        if counter {
            sc = sc.counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1);
        }
        let s = sc.build();
        let angel = bf(&s, P1, &SERRA_ANGEL);
        let s = resolve_top(&cast(
            &s,
            P0,
            &BRING_LOW,
            vec![obj(angel)],
            Payment::from_pool(),
        ));
        // 5/5 with the counter survives 3 and dies to 5; 4/4 survives 3.
        assert_eq!(in_gy(&s, P1, &SERRA_ANGEL), counter);
        if !counter {
            assert_eq!(s.object(angel).unwrap().damage, 3);
        }
    }
}

#[test]
fn burn_away_exiles_the_graveyard_when_the_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[BURN_AWAY])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[SHOCK, FOREST])
        .graveyard(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &BURN_AWAY,
        vec![obj(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&s);
    assert!(
        s.player(P1).graveyard.is_empty(),
        "their graveyard is exiled"
    );
    assert!(in_gy(&s, P0, &ISLAND), "not the caster's");
}

#[test]
fn burn_away_does_nothing_more_if_the_creature_survives() {
    let s = Scenario::new()
        .hand(P0, &[BURN_AWAY])
        .battlefield(P1, &[ROTTING_MASTODON])
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 5)
        .build();
    let mastodon = bf(&s, P1, &ROTTING_MASTODON);
    let s = settle(&cast(
        &s,
        P0,
        &BURN_AWAY,
        vec![obj(mastodon)],
        Payment::from_pool(),
    ));
    assert!(on_bf(&s, P1, &ROTTING_MASTODON));
    assert!(in_gy(&s, P1, &SHOCK));
}

#[test]
fn craters_claws_deals_x_plus_two_with_ferocious() {
    for ferocious in [false, true] {
        let mut sc = Scenario::new()
            .hand(P0, &[CRATERS_CLAWS])
            .mana(P0, ManaType::Red, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let s = resolve_top(&cast_x(
            &s,
            P0,
            &CRATERS_CLAWS,
            vec![Target::Player(P1)],
            2,
            Payment::from_pool(),
        ));
        assert_eq!(life(&s, P1), if ferocious { 16 } else { 18 });
    }
}

#[test]
fn swift_kick_pumps_and_fights() {
    let s = Scenario::new()
        .hand(P0, &[SWIFT_KICK])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    // The first target must be yours, the second not.
    assert!(
        try_cast(
            &s,
            P0,
            &SWIFT_KICK,
            vec![obj(giant), obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &SWIFT_KICK,
        vec![obj(bears), obj(giant)],
        Payment::from_pool(),
    ));
    assert!(
        in_gy(&s, P1, &HILL_GIANT),
        "3 power after +1/+0 kills the 3/3"
    );
    assert!(in_gy(&s, P0, &GRIZZLY_BEARS), "3 damage from the giant");
}

// ----- Dragon Grip --------------------------------------------------------

#[test]
fn dragon_grip_gives_plus_two_first_strike_and_flash_with_ferocious() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DRAGON_GRIP, P0, &GRIZZLY_BEARS)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert_eq!(stats(&s, bears), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::FirstStrike));
    // Flash only with a power 4 creature.
    for (ferocious, ok) in [(false, false), (true, true)] {
        let mut sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .hand(P0, &[DRAGON_GRIP])
            .battlefield(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Red, 3);
        if ferocious {
            sc = sc.battlefield(P0, &[SERRA_ANGEL]);
        }
        let s = sc.build();
        let bears = bf(&s, P0, &GRIZZLY_BEARS);
        let s = attack(&s, P0, &[bears], P1);
        let r = try_cast(&s, P0, &DRAGON_GRIP, vec![obj(bears)], Payment::from_pool());
        assert_eq!(r.is_ok(), ok);
    }
}

// ----- Goblinslide, Hordeling Outburst --------------------------------------

#[test]
fn goblinslide_pays_one_for_a_hasty_goblin() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLINSLIDE])
        .hand(P0, &[SHOCK, SHOCK])
        .mana(P0, ManaType::Red, 3)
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
    let goblins = tokens_named(&s, P0, "Goblin Token");
    assert_eq!(goblins.len(), 1);
    assert!(s.has_keyword(goblins[0], Keyword::Haste));
    // Declined: no token.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(tokens_named(&s, P0, "Goblin Token").len(), 1);
}

#[test]
fn goblinslide_ignores_creature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GOBLINSLIDE])
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = settle(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.pending.is_none());
    assert!(tokens_named(&s, P0, "Goblin Token").is_empty());
}

#[test]
fn hordeling_outburst_makes_three_goblins() {
    let s = Scenario::new()
        .hand(P0, &[HORDELING_OUTBURST])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HORDELING_OUTBURST,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Goblin Token").len(), 3);
}

// ----- Howl of the Horde --------------------------------------------------

/// Resolves everything, choosing the same targets for each copy of a spell
/// that offers new ones.
fn settle_copies(s: &GameState, targets: Vec<Target>) -> GameState {
    let mut s = s.clone();
    for _ in 0..20 {
        if s.pending.is_some() {
            s = choose_targets(&s, P0, targets.clone());
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

#[test]
fn howl_of_the_horde_copies_the_next_instant_or_sorcery_once_or_twice_with_raid() {
    for (attacked, copies) in [(false, 1), (true, 2)] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[HOWL_OF_THE_HORDE, SHOCK, SHOCK])
            .mana(P0, ManaType::Red, 5)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &HOWL_OF_THE_HORDE,
            vec![],
            Payment::from_pool(),
        ));
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = settle_copies(&s, vec![Target::Player(P1)]);
        assert_eq!(life(&s, P1), 20 - 2 * (1 + copies), "attacked: {attacked}");
        // Only the next spell: a second Shock isn't copied.
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        let s = settle_copies(&s, vec![Target::Player(P1)]);
        assert_eq!(life(&s, P1), 20 - 2 * (2 + copies));
    }
}

// ----- Jeering Instigator -------------------------------------------------

#[test]
fn jeering_instigator_steals_a_creature_when_turned_face_up_on_your_turn() {
    let s = Scenario::new()
        .hand(P0, &[JEERING_INSTIGATOR])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 6)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let cub = bf(&s, P1, &BEAR_CUB);
    let (s, id) = cast_face_down(&s, &JEERING_INSTIGATOR);
    let s = turn_up(&s, id);
    let s = target_if_asked(&s, P0, vec![obj(cub)]);
    let s = settle(&s);
    assert_eq!(s.object(cub).unwrap().controller, P0);
    assert!(!s.object(cub).unwrap().tapped, "untapped");
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert_eq!(s.object(bears).unwrap().controller, P1);
    // It's not a legal target itself ("another").
    assert_eq!(stats(&s, id), (Some(2), Some(1)));
}

// ----- Leaping Master -----------------------------------------------------

#[test]
fn leaping_master_gains_flying_for_two_and_white() {
    let s = Scenario::new()
        .battlefield(P0, &[LEAPING_MASTER])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Red, 2)
        .build();
    let id = bf(&s, P0, &LEAPING_MASTER);
    let i = ability_index(&s, id, "gains flying");
    let s = resolve_top(&activate(&s, P0, id, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(id, Keyword::Flying));
}

// ----- Mardu Blazebringer -------------------------------------------------

#[test]
fn mardu_blazebringer_is_sacrificed_at_end_of_combat_after_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MARDU_BLAZEBRINGER])
        .build();
    let id = bf(&s, P0, &MARDU_BLAZEBRINGER);
    let s = attack(&s, P0, &[id], P1);
    let s = settle(&s);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(in_gy(&s, P0, &MARDU_BLAZEBRINGER));
    assert_eq!(life(&s, P1), 16, "it dealt its damage first");
}

#[test]
fn mardu_blazebringer_is_sacrificed_after_blocking_too() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .active_player(P1)
        .battlefield(P0, &[MARDU_BLAZEBRINGER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let blazebringer = bf(&s, P0, &MARDU_BLAZEBRINGER);
    let s = attack(&s, P1, &[bears], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, blazebringer, bears);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
    });
    let s = settle(&s);
    assert!(in_gy(&s, P0, &MARDU_BLAZEBRINGER));
}

// ----- Raid creatures -----------------------------------------------------

#[test]
fn mardu_heart_piercer_deals_two_only_with_raid() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[MARDU_HEART_PIERCER])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MARDU_HEART_PIERCER,
            vec![],
            Payment::from_pool(),
        ));
        let s = target_if_asked(&s, P0, vec![Target::Player(P1)]);
        let s = settle(&s);
        assert_eq!(life(&s, P1), if attacked { 18 } else { 20 });
    }
}

#[test]
fn mardu_warshrieker_adds_red_white_and_black_with_raid() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[MARDU_WARSHRIEKER])
            .mana(P0, ManaType::Red, 4)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &MARDU_WARSHRIEKER,
            vec![],
            Payment::from_pool(),
        ));
        let pool = &s.player(P0).mana_pool;
        assert_eq!(pool.total(), if attacked { 3 } else { 0 });
    }
}

#[test]
fn war_name_aspirant_enters_with_a_counter_only_with_raid() {
    for attacked in [false, true] {
        let s = Scenario::new()
            .attacked_this_turn(attacked)
            .hand(P0, &[WAR_NAME_ASPIRANT])
            .mana(P0, ManaType::Red, 2)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &WAR_NAME_ASPIRANT,
            vec![],
            Payment::from_pool(),
        ));
        let id = bf(&s, P0, &WAR_NAME_ASPIRANT);
        assert_eq!(counters(&s, id), u32::from(attacked));
        assert_eq!(
            stats(&s, id),
            if attacked {
                (Some(3), Some(2))
            } else {
                (Some(2), Some(1))
            }
        );
    }
}

#[test]
fn war_name_aspirant_cant_be_blocked_by_power_one_or_less() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[WAR_NAME_ASPIRANT])
        .battlefield(P1, &[LLANOWAR_ELVES, GRIZZLY_BEARS])
        .build();
    let aspirant = bf(&s, P0, &WAR_NAME_ASPIRANT);
    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = attack(&s, P0, &[aspirant], P1);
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
                    attacker: aspirant,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(try_block(elves).is_err());
    assert!(try_block(bears).is_ok());
}

// ----- Sarkhan, the Dragonspeaker -----------------------------------------

#[test]
fn sarkhan_becomes_a_dragon_and_deals_four() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_DRAGONSPEAKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_THE_DRAGONSPEAKER);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let i = ability_index(&s, sarkhan, "becomes a legendary 4/4");
    let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, sarkhan), (Some(4), Some(4)));
    for k in [Keyword::Flying, Keyword::Indestructible, Keyword::Haste] {
        assert!(s.has_keyword(sarkhan, k));
    }
    let c = s.characteristics(sarkhan).expect("characteristics");
    assert!(c.has_subtype("Dragon"));
    assert!(c.has_type(CardType::Creature));
    assert_eq!(s.object(sarkhan).unwrap().counter(&CounterKind::Loyalty), 5);

    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_DRAGONSPEAKER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_THE_DRAGONSPEAKER);
    let i = ability_index(&s, sarkhan, "deals 4 damage");
    let s =
        resolve_top(&activate(&s, P0, sarkhan, i, vec![obj(angel)], Payment::from_pool()).unwrap());
    assert!(in_gy(&s, P1, &SERRA_ANGEL));
    assert_eq!(s.object(sarkhan).unwrap().counter(&CounterKind::Loyalty), 1);
}

#[test]
fn sarkhan_ultimate_gives_an_emblem() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_DRAGONSPEAKER])
        .counters(P0, &SARKHAN_THE_DRAGONSPEAKER, CounterKind::Loyalty, 2)
        .hand(P0, &[SHOCK])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let sarkhan = bf(&s, P0, &SARKHAN_THE_DRAGONSPEAKER);
    let i = ability_index(&s, sarkhan, "emblem");
    let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        !on_bf(&s, P0, &SARKHAN_THE_DRAGONSPEAKER),
        "6 loyalty spent"
    );
    // The end step empties the hand.
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(s.player(P0).hand.is_empty());
}

// ----- Summit Prowler, Valley Dasher --------------------------------------

#[test]
fn summit_prowler_is_a_four_three() {
    let s = Scenario::new().battlefield(P0, &[SUMMIT_PROWLER]).build();
    assert_eq!(stats(&s, bf(&s, P0, &SUMMIT_PROWLER)), (Some(4), Some(3)));
}

#[test]
fn valley_dasher_has_haste_and_must_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VALLEY_DASHER])
        .build();
    let id = bf(&s, P0, &VALLEY_DASHER);
    assert!(s.has_keyword(id, Keyword::Haste));
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "it attacks each combat if able"
    );
    let s = attack(&s, P0, &[id], P1);
    assert!(s.object(id).unwrap().tapped);
}

/// Rules 702.37e, 701.20a: casts `card` face down for {3}, then turns it
/// face up by revealing the other copy in hand (which stays there); returns
/// the state and the permanent, its "turned face up" trigger pending.
fn turn_up_revealing_ktk_r(card: &OracleId, setup: Scenario) -> (GameState, ObjectId) {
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
fn horde_ambusher_turns_face_up_revealing_a_red_card() {
    let (s, _) = turn_up_revealing_ktk_r(
        &HORDE_AMBUSHER,
        Scenario::new().battlefield(P1, &[GRIZZLY_BEARS]),
    );
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = resolve_top(&s);
    assert!(
        s.continuous_effects
            .iter()
            .any(|e| e.affected.contains(&bears))
    );
}

/// "Whenever this creature blocks, it deals 1 damage to you."
#[test]
fn horde_ambusher_deals_one_damage_to_you_when_it_blocks() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HORDE_AMBUSHER])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ambusher = s.find_on_battlefield(P1, &HORDE_AMBUSHER).unwrap();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, ambusher, bears);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
}
