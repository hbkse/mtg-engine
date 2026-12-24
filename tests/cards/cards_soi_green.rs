//! Behaviour tests for the green Shadows over Innistrad (SOI) cards: each
//! test casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

fn in_gy(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_in_graveyard(p, card).is_some()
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

fn clue() -> CardDefinition {
    mtg_engine::cards::token(&mtg_engine::cards::token_ids::CLUE).unwrap()
}

fn flyer() -> CardDefinition {
    CardDefinition::creature(OracleId::new("test-flyer"), "Flyer", "{1}", &[], 1, 1)
        .with_keywords(&[Keyword::Flying])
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
    bolt(s, p, Target::Player(other))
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

/// Whether P1 may declare `blocker` blocking `attacker`.
fn may_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    apply(
        s,
        GameAction::declare_blockers(P1, vec![BlockDeclaration { blocker, attacker }]).build(),
        &ApplyFlags::NONE,
    )
    .is_ok()
}

const FOUR_TYPES: [OracleId; 4] = [LIGHTNING_BOLT, BEAR_CUB, MOUNTAIN, BURN_FROM_WITHIN];

#[test]
fn aim_high_untaps_and_gives_plus_two_plus_two_and_reach() {
    let s = Scenario::new()
        .hand(P0, &[AIM_HIGH])
        .battlefield_tapped(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(s.object(bear).unwrap().tapped);
    let s = resolve_top(&cast(
        &s,
        P0,
        &AIM_HIGH,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert!(!s.object(bear).unwrap().tapped);
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    assert!(s.has_keyword(bear, Keyword::Reach));
}

#[test]
fn autumnal_gloom_mills_and_transforms_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Black, 1)
        .build();
    let g = bf(&s, P0, &AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX);
    let i = ability_index(&s, g, "Mill a card");
    let s = resolve_top(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(in_gy(&s, P0, &ISLAND));
    // The end step: four types transform it, three don't.
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_all(&end(&with(&FOUR_TYPES)));
    let a = bf(&s, P0, &AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX);
    assert_eq!((s.power(a), s.toughness(a)), (Some(4), Some(4)));
    assert!(s.has_keyword(a, Keyword::Trample) && s.has_keyword(a, Keyword::Hexproof));
    let s = advance_until(&with(&FOUR_TYPES[..3]), |s| {
        s.turn.step == Step::End || !s.stack.is_empty()
    });
    assert!(s.stack.is_empty(), "three types: no trigger");
}

#[test]
fn briarbridge_patrol_investigates_once_when_it_damages_creatures() {
    let setup = |blockers: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BRIARBRIDGE_PATROL])
            .battlefield(P1, blockers)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let fight = |s: &GameState, blocks: usize| {
        let p = bf(s, P0, &BRIARBRIDGE_PATROL);
        let mut s = advance_until(&attack(s, P0, &[p], P1), |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        if blocks > 0 {
            let blockers: Vec<_> = s
                .permanents()
                .filter(|o| o.controller == P1)
                .map(|o| o.id)
                .take(blocks)
                .collect();
            s = act(
                &s,
                GameAction::declare_blockers(
                    P1,
                    blockers
                        .into_iter()
                        .map(|b| BlockDeclaration {
                            blocker: b,
                            attacker: p,
                        })
                        .collect(),
                )
                .build(),
            );
        }
        advance_until(&s, |s| s.turn.step == Step::EndOfCombat)
    };
    // One blocker: one Clue.
    let s = fight(&setup(&[BEAR_CUB]), 1);
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
    // Two blockers damaged at the same time: still one Clue.
    let s = fight(&setup(&[BEAR_CUB, BEAR_CUB]), 2);
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
    // Unblocked: damage to a player isn't damage to a creature.
    let s = fight(&setup(&[BEAR_CUB]), 0);
    assert!(tokens_named(&s, P0, "Clue Token").is_empty());
}

#[test]
fn briarbridge_patrol_puts_a_creature_in_after_three_clues_were_sacrificed() {
    let sc = |clues: usize| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[BRIARBRIDGE_PATROL])
            .hand(P0, &[HULKING_DEVIL])
            .mana(P0, ManaType::Green, 6)
            .unknown_library(P0, 8)
            .unknown_library(P1, 5);
        for _ in 0..clues {
            sc = sc.permanent(P0, clue());
        }
        sc.build()
    };
    let crack = |s: &GameState| {
        let c = tokens_named(s, P0, "Clue Token")[0];
        let i = ability_index(s, c, "Sacrifice");
        resolve_top(&activate(s, P0, c, i, vec![], Payment::from_pool()).unwrap())
    };
    let end = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.step == Step::End && (!s.stack.is_empty() || s.pending.is_some())
        })
    };
    let s = crack(&crack(&crack(&sc(3))));
    let s = end(&s);
    let s = resolve_top(&s);
    let devil = s.find_in_hand(P0, &HULKING_DEVIL).unwrap();
    let s = choose(&s, P0, vec![devil]);
    assert!(s.find_on_battlefield(P0, &HULKING_DEVIL).is_some());
    // Two Clues aren't enough.
    let s = crack(&crack(&sc(2)));
    let s = advance_until(&s, |s| s.turn.step == Step::End || !s.stack.is_empty());
    assert!(s.stack.is_empty());
}

#[test]
fn byway_courier_investigates_when_it_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[BYWAY_COURIER])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let c = bf(&s, P0, &BYWAY_COURIER);
    let s = resolve_all(&bolt(&s, P0, obj(c)));
    assert!(in_gy(&s, P0, &BYWAY_COURIER));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
}

#[test]
fn clip_wings_sacrifices_a_flyer_of_the_opponents_choice() {
    let s = Scenario::new()
        .hand(P0, &[CLIP_WINGS, CLIP_WINGS])
        .battlefield(P1, &[BEAR_CUB])
        .permanent(P1, flyer())
        .permanent(P0, flyer())
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &CLIP_WINGS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield_named(P1, "Flyer").is_none());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield_named(P0, "Flyer").is_some());
    // No flyer left: nothing is sacrificed.
    let s = resolve_top(&cast(&s, P0, &CLIP_WINGS, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn confront_the_unknown_counts_the_new_clue() {
    let s = Scenario::new()
        .hand(P0, &[CONFRONT_THE_UNKNOWN])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, clue())
        .permanent(P1, clue())
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &CONFRONT_THE_UNKNOWN,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 2);
    assert_eq!(
        (s.power(bear), s.toughness(bear)),
        (Some(4), Some(4)),
        "+2: the opponent's Clue doesn't count"
    );
}

#[test]
fn crawling_sensation_mills_and_makes_an_insect_for_the_first_lands_each_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(
            P0,
            &[
                CRAWLING_SENSATION,
                AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX,
                SWAMP,
            ],
        )
        .library(P0, &[ISLAND, MOUNTAIN, MOUNTAIN, BEAR_CUB, BEAR_CUB])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = resolve_all(&s);
    assert!(in_gy(&s, P0, &ISLAND) && in_gy(&s, P0, &MOUNTAIN));
    assert_eq!(
        tokens_named(&s, P0, "Insect Token").len(),
        1,
        "once for two lands"
    );
    // A second land this turn: not the first time.
    let g = bf(&s, P0, &AUTUMNAL_GLOOM_ANCIENT_OF_THE_EQUINOX);
    let swamp = bf(&s, P0, &SWAMP);
    let i = ability_index(&s, g, "Mill a card");
    let s = resolve_all(&activate(&s, P0, g, i, vec![], Payment::tap(&[swamp])).unwrap());
    assert_eq!(s.player(P0).graveyard.len(), 3);
    assert_eq!(tokens_named(&s, P0, "Insect Token").len(), 1);
}

#[test]
fn crawling_sensation_ignores_nonland_cards_and_declined_mills() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[CRAWLING_SENSATION])
        .library(P0, &[BEAR_CUB, BEAR_CUB, ISLAND])
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P0, 1);
    let s = resolve_all(&s);
    assert!(tokens_named(&s, P0, "Insect Token").is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 2);
}

#[test]
fn cryptolith_rite_lets_creatures_tap_for_any_color() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[CRYPTOLITH_RITE, BEAR_CUB])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = activate_choosing(&s, bear, 0, ManaType::Blue, Payment::default());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert!(s.object(bear).unwrap().tapped);
}

#[test]
fn cult_of_the_waxing_moon_makes_a_wolf_when_a_permanent_becomes_a_non_human() {
    let sc = |back: bool| {
        let s = Scenario::new()
            .battlefield(P0, &[CULT_OF_THE_WAXING_MOON])
            .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
            .mana(P0, ManaType::Red, 2)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if back {
            s.battlefield_transformed(P0, &[HINTERLAND_LOGGER_TIMBER_SHREDDER])
        } else {
            s.battlefield(P0, &[HINTERLAND_LOGGER_TIMBER_SHREDDER])
        }
        .build()
    };
    // No spells: the Human becomes a Werewolf: a Wolf.
    let s = advance_until(&sc(false), |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Wolf Token").len(), 1);
    // The back face becoming a Human doesn't.
    let s = bolt_face(&bolt_face(&sc(true), P0), P0);
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(
        s.power(bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER)),
        Some(2)
    );
    assert!(tokens_named(&s, P0, "Wolf Token").is_empty());
}

#[test]
fn deathcap_cultivator_taps_for_b_or_g_and_gets_deathtouch() {
    let s = Scenario::new()
        .battlefield(P0, &[DEATHCAP_CULTIVATOR])
        .build();
    let d = bf(&s, P0, &DEATHCAP_CULTIVATOR);
    assert!(!s.has_keyword(d, Keyword::Deathtouch));
    let s = activate_choosing(&s, d, 0, ManaType::Black, Payment::default());
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Black), 1);
    assert!(
        apply(
            &s,
            GameAction::activate(P0, d, 0)
                .mana_choice(ManaType::Red)
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "only {{B}} or {{G}}"
    );
    let with = Scenario::new()
        .battlefield(P0, &[DEATHCAP_CULTIVATOR])
        .graveyard(P0, &FOUR_TYPES)
        .build();
    assert!(with.has_keyword(bf(&with, P0, &DEATHCAP_CULTIVATOR), Keyword::Deathtouch));
}

#[test]
fn duskwatch_recruiter_transforms_digs_for_creatures_and_discounts_creatures() {
    check_werewolf(&DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER, 2, 3);
    let s = Scenario::new()
        .battlefield(P0, &[DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER])
        .library(P0, &[ISLAND, BEAR_CUB, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Green, 3)
        .build();
    let d = bf(&s, P0, &DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER);
    let i = ability_index(&s, d, "Look at the top three");
    let s = resolve_top(&activate(&s, P0, d, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_some(), "the creature is chosen");
    let bear = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(BEAR_CUB))
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // The back face: creature spells cost {1} less.
    let s = Scenario::new()
        .battlefield_transformed(P0, &[DUSKWATCH_RECRUITER_KRALLENHORDE_HOWLER])
        .hand(P0, &[HULKING_DEVIL, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &HULKING_DEVIL, vec![], Payment::from_pool()));
    assert!(
        s.find_on_battlefield(P0, &HULKING_DEVIL).is_some(),
        "{{3}}{{R}} for 3"
    );
}

#[test]
fn equestrian_skill_gives_plus_three_and_trample_to_humans() {
    let s = Scenario::new()
        .hand(P0, &[EQUESTRIAN_SKILL, EQUESTRIAN_SKILL])
        .battlefield(P0, &[BYWAY_COURIER, BEAR_CUB])
        .mana(P0, ManaType::Green, 8)
        .build();
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &EQUESTRIAN_SKILL,
        vec![obj(human)],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(human), s.toughness(human)), (Some(6), Some(5)));
    assert!(s.has_keyword(human, Keyword::Trample));
    let s = resolve_top(&cast(
        &s,
        P0,
        &EQUESTRIAN_SKILL,
        vec![obj(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(5));
    assert!(!s.has_keyword(bear, Keyword::Trample));
}

#[test]
fn fork_in_the_road_puts_one_land_in_hand_and_one_in_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[FORK_IN_THE_ROAD])
        .library(P0, &[BEAR_CUB, ISLAND, FOREST, MOUNTAIN])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORK_IN_THE_ROAD,
        vec![],
        Payment::from_pool(),
    ));
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search: {other:?}"),
    };
    assert_eq!(cands.len(), 3, "the basic lands only");
    let s = choose(&s, P0, vec![cands[0], cands[1]]);
    // One of the two goes to the hand, the other to the graveyard.
    let s = choose(&s, P0, vec![cands[0]]);
    assert_eq!(s.player(P0).hand.len(), 1, "one land in hand");
    assert_eq!(s.player(P0).graveyard.len(), 2, "the spell and one land");
    assert_eq!(s.player(P0).library.len(), 2, "the Bear and a land remain");
    assert!(in_gy(&s, P0, &FORK_IN_THE_ROAD));
}

#[test]
fn gloomwidow_blocks_only_flyers() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, flyer())
        .battlefield(P1, &[GLOOMWIDOW])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let fl = s.find_on_battlefield_named(P0, "Flyer").unwrap();
    let w = bf(&s, P1, &GLOOMWIDOW);
    assert!(s.has_keyword(w, Keyword::Reach));
    let s = advance_until(&attack(&s, P0, &[bear, fl], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(!may_block(&s, w, bear));
    assert!(may_block(&s, w, fl));
}

#[test]
fn graf_mole_gains_life_when_you_sacrifice_a_clue() {
    let s = Scenario::new()
        .battlefield(P0, &[GRAF_MOLE])
        .permanent(P0, clue())
        .permanent(P1, clue())
        .mana(P0, ManaType::Green, 4)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let c = tokens_named(&s, P0, "Clue Token")[0];
    let i = ability_index(&s, c, "Sacrifice");
    let s = resolve_all(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 23);
    // The opponent's Clue doesn't count.
    let theirs = tokens_named(&s, P1, "Clue Token")[0];
    let mut s = s;
    s.player_mut(P1).mana_pool.add(ManaType::Green, 2);
    s.priority = Some(P1);
    let i = ability_index(&s, theirs, "Sacrifice");
    let s = resolve_all(&activate(&s, P1, theirs, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 23);
}

#[test]
fn hermit_of_the_natterknolls_draws_when_an_opponent_casts_on_your_turn() {
    let sc = |active: PlayerId, back: bool| {
        let s = Scenario::new()
            .active_player(active)
            .hand(P1, &[LIGHTNING_BOLT])
            .mana(P1, ManaType::Red, 1)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5);
        if back {
            s.battlefield_transformed(
                P0,
                &[HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS],
            )
        } else {
            s.battlefield(
                P0,
                &[HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS],
            )
        }
        .build()
    };
    let cast_in_response = |s: &GameState| {
        // The active player passes; the opponent casts.
        let s = act(s, GameAction::pass(s.priority.unwrap()));
        resolve_all(&cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Player(P0)],
            Payment::from_pool(),
        ))
    };
    let s = sc(P0, false);
    let hand = s.player(P0).hand.len();
    let s = cast_in_response(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 1);
    let s = sc(P0, true);
    let hand = s.player(P0).hand.len();
    let s = cast_in_response(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2, "Lone Wolf draws two");
    // On the opponent's turn: nothing.
    let s = sc(P1, false);
    let hand = s.player(P0).hand.len();
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), hand);
}

#[test]
fn hermit_of_the_natterknolls_transforms_and_back() {
    check_werewolf(
        &HERMIT_OF_THE_NATTERKNOLLS_LONE_WOLF_OF_THE_NATTERKNOLLS,
        2,
        3,
    );
}

#[test]
fn hinterland_logger_transforms_and_back() {
    check_werewolf(&HINTERLAND_LOGGER_TIMBER_SHREDDER, 2, 4);
    let s = Scenario::new()
        .battlefield_transformed(P0, &[HINTERLAND_LOGGER_TIMBER_SHREDDER])
        .build();
    assert!(s.has_keyword(
        bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER),
        Keyword::Trample
    ));
}

#[test]
fn howlpack_resurgence_pumps_your_wolves_and_werewolves() {
    let s = Scenario::new()
        .hand(P0, &[HOWLPACK_RESURGENCE])
        .battlefield(
            P0,
            &[HOWLPACK_WOLF, HINTERLAND_LOGGER_TIMBER_SHREDDER, BEAR_CUB],
        )
        .battlefield(P1, &[HOWLPACK_WOLF])
        .mana(P0, ManaType::Green, 3)
        .build();
    let wolf = bf(&s, P0, &HOWLPACK_WOLF);
    let logger = bf(&s, P0, &HINTERLAND_LOGGER_TIMBER_SHREDDER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &HOWLPACK_WOLF);
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOWLPACK_RESURGENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!((s.power(wolf), s.toughness(wolf)), (Some(4), Some(4)));
    assert!(s.has_keyword(wolf, Keyword::Trample));
    assert_eq!((s.power(logger), s.toughness(logger)), (Some(3), Some(2)));
    assert!(s.has_keyword(logger, Keyword::Trample));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(theirs), Some(3));
}

#[test]
fn howlpack_resurgence_has_flash() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[HOWLPACK_RESURGENCE])
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = resolve_top(&cast(
        &s,
        P0,
        &HOWLPACK_RESURGENCE,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P0, &HOWLPACK_RESURGENCE).is_some());
}

#[test]
fn inexorable_blob_makes_an_attacking_ooze_with_delirium() {
    let setup = |yard: &[OracleId]| {
        Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[INEXORABLE_BLOB])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup(&FOUR_TYPES);
    let b = bf(&s, P0, &INEXORABLE_BLOB);
    let s = resolve_all(&attack(&s, P0, &[b], P1));
    let oozes = tokens_named(&s, P0, "Ooze Token");
    assert_eq!(oozes.len(), 1);
    let o = oozes[0];
    assert_eq!((s.power(o), s.toughness(o)), (Some(3), Some(3)));
    assert!(s.object(o).unwrap().tapped);
    assert!(s.object(o).unwrap().is_attacking());
    let s = setup(&FOUR_TYPES[..3]);
    let b = bf(&s, P0, &INEXORABLE_BLOB);
    let s = attack(&s, P0, &[b], P1);
    assert!(s.stack.is_empty());
    assert!(tokens_named(&s, P0, "Ooze Token").is_empty());
}

#[test]
fn intrepid_provisioner_pumps_another_human() {
    let s = Scenario::new()
        .hand(P0, &[INTREPID_PROVISIONER])
        .battlefield(P0, &[BYWAY_COURIER, BEAR_CUB])
        .battlefield(P1, &[BYWAY_COURIER])
        .mana(P0, ManaType::Green, 4)
        .build();
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BYWAY_COURIER);
    let s = resolve_top(&cast(
        &s,
        P0,
        &INTREPID_PROVISIONER,
        vec![],
        Payment::from_pool(),
    ));
    let prov = bf(&s, P0, &INTREPID_PROVISIONER);
    for bad in [bear, theirs, prov] {
        assert!(
            apply(
                &s,
                GameAction::ChooseTargets {
                    player: P0,
                    targets: vec![obj(bad)],
                },
                &ApplyFlags::NONE,
            )
            .is_err()
        );
    }
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(human)]));
    assert_eq!((s.power(human), s.toughness(human)), (Some(5), Some(4)));
    assert!(s.has_keyword(prov, Keyword::Trample));
    assert_eq!(s.power(prov), Some(3));
}

#[test]
fn kessig_dire_swine_tramples_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_DIRE_SWINE])
        .graveyard(P0, &FOUR_TYPES)
        .build();
    assert!(s.has_keyword(bf(&s, P0, &KESSIG_DIRE_SWINE), Keyword::Trample));
    let s = Scenario::new()
        .battlefield(P0, &[KESSIG_DIRE_SWINE])
        .graveyard(P0, &FOUR_TYPES[..3])
        .build();
    assert!(!s.has_keyword(bf(&s, P0, &KESSIG_DIRE_SWINE), Keyword::Trample));
}

#[test]
fn lambholt_pacifist_attacks_only_with_a_big_creature() {
    check_werewolf(&LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER, 3, 4);
    let attempt = |extra: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER])
            .battlefield(P0, extra)
            .build();
        let p = bf(&s, P0, &LAMBHOLT_PACIFIST_LAMBHOLT_BUTCHER);
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: p,
                    target: AttackTarget::Player(P1),
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(!attempt(&[]), "alone");
    assert!(!attempt(&[BEAR_CUB]), "a 2/2 isn't enough");
    assert!(attempt(&[HULKING_DEVIL]), "a 5/2");
}

#[test]
fn loam_dryad_taps_itself_and_another_creature_for_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[LOAM_DRYAD, BEAR_CUB])
        .build();
    let d = bf(&s, P0, &LOAM_DRYAD);
    let bear = bf(&s, P0, &BEAR_CUB);
    // Needs another untapped creature.
    assert!(
        apply(
            &s,
            GameAction::activate(P0, d, 0)
                .mana_choice(ManaType::White)
                .build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = activate_choosing(
        &s,
        d,
        0,
        ManaType::White,
        Payment {
            additional: vec![AdditionalCost::Tap(vec![bear])],
            ..Payment::default()
        },
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::White), 1);
    assert!(s.object(d).unwrap().tapped && s.object(bear).unwrap().tapped);
}

/// Activates `ability` of `source`, naming the colour of the mana it makes.
fn activate_choosing(
    s: &GameState,
    source: ObjectId,
    ability: usize,
    color: ManaType,
    payment: Payment,
) -> GameState {
    act(
        s,
        GameAction::activate(P0, source, ability)
            .mana_choice(color)
            .payment(payment)
            .build(),
    )
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

#[test]
fn might_beyond_reason_puts_two_counters_or_three_with_delirium() {
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[MIGHT_BEYOND_REASON])
            .battlefield(P0, &[BEAR_CUB])
            .graveyard(P0, yard)
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    for (yard, n) in [(&FOUR_TYPES[..], 3), (&FOUR_TYPES[..3], 2)] {
        let s = with(yard);
        let bear = bf(&s, P0, &BEAR_CUB);
        let s = resolve_top(&cast(
            &s,
            P0,
            &MIGHT_BEYOND_REASON,
            vec![obj(bear)],
            Payment::from_pool(),
        ));
        assert_eq!(counters(&s, bear), n);
    }
}

#[test]
fn moldgraf_scavenger_gets_plus_three_with_delirium() {
    let s = Scenario::new()
        .battlefield(P0, &[MOLDGRAF_SCAVENGER])
        .graveyard(P0, &FOUR_TYPES)
        .build();
    assert_eq!(s.power(bf(&s, P0, &MOLDGRAF_SCAVENGER)), Some(3));
    let s = Scenario::new()
        .battlefield(P0, &[MOLDGRAF_SCAVENGER])
        .graveyard(P0, &FOUR_TYPES[..3])
        .build();
    let m = bf(&s, P0, &MOLDGRAF_SCAVENGER);
    assert_eq!((s.power(m), s.toughness(m)), (Some(0), Some(4)));
}

#[test]
fn moonlight_hunt_has_wolves_and_werewolves_deal_damage() {
    let s = Scenario::new()
        .hand(P0, &[MOONLIGHT_HUNT])
        .battlefield(
            P0,
            &[HOWLPACK_WOLF, HINTERLAND_LOGGER_TIMBER_SHREDDER, BEAR_CUB],
        )
        .battlefield(P1, &[CANYON_MINOTAUR])
        .mana(P0, ManaType::Green, 2)
        .build();
    let m = bf(&s, P1, &CANYON_MINOTAUR);
    let mine = bf(&s, P0, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &MOONLIGHT_HUNT,
            vec![obj(mine)],
            Payment::from_pool()
        )
        .is_err(),
        "a creature you don't control"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &MOONLIGHT_HUNT,
        vec![obj(m)],
        Payment::from_pool(),
    ));
    assert!(
        in_gy(&s, P1, &CANYON_MINOTAUR),
        "3 + 2 damage; the Bear doesn't deal any"
    );
    assert_eq!(s.object(mine).unwrap().damage, 0);
}

#[test]
fn obsessive_skinner_puts_counters_on_entering_and_with_delirium() {
    let s = Scenario::new()
        .hand(P0, &[OBSESSIVE_SKINNER])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &OBSESSIVE_SKINNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(counters(&s, bear), 1);
    // At the opponent's upkeep, with delirium.
    let with = |yard: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[OBSESSIVE_SKINNER, BEAR_CUB])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = with(&FOUR_TYPES);
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = resolve_all(&choose_targets(&s, P0, vec![obj(bear)]));
    assert_eq!(counters(&s, bear), 1);
    let s = advance_until(&with(&FOUR_TYPES[..3]), |s| {
        s.turn.number == 2
            && (s.turn.step == Step::Draw
                || !s.stack.is_empty()
                || matches!(s.pending, Some(Decision::TriggerTargets { .. })))
    });
    assert_eq!(s.turn.step, Step::Draw, "no trigger without delirium");
}

#[test]
fn pack_guardian_flashes_in_and_may_discard_a_land_for_a_wolf() {
    let sc = |hand: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .hand(P0, &[PACK_GUARDIAN])
            .hand(P0, hand)
            .mana(P0, ManaType::Green, 4)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let enter = |s: &GameState| {
        let s = act(s, GameAction::pass(P1));
        resolve_top(&cast(&s, P0, &PACK_GUARDIAN, vec![], Payment::from_pool()))
    };
    let s = enter(&sc(&[FOREST, BEAR_CUB]));
    assert!(s.pending.is_some() || !s.stack.is_empty());
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(in_gy(&s, P0, &FOREST));
    assert_eq!(tokens_named(&s, P0, "Wolf Token").len(), 1);
    // Declined.
    let s = enter(&sc(&[FOREST]));
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = choose(&s, P0, vec![]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(tokens_named(&s, P0, "Wolf Token").is_empty());
}

#[test]
fn quilled_wolf_grows_for_six() {
    let s = Scenario::new()
        .battlefield(P0, &[QUILLED_WOLF])
        .mana(P0, ManaType::Green, 6)
        .build();
    let w = bf(&s, P0, &QUILLED_WOLF);
    let i = ability_index(&s, w, "+4/+4");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(w), s.toughness(w)), (Some(6), Some(6)));
}

#[test]
fn root_out_destroys_an_artifact_or_enchantment_and_investigates() {
    let s = Scenario::new()
        .hand(P0, &[ROOT_OUT])
        .battlefield(P1, &[CRYPTOLITH_RITE, BEAR_CUB])
        .permanent(P1, clue())
        .mana(P0, ManaType::Green, 6)
        .build();
    let ench = bf(&s, P1, &CRYPTOLITH_RITE);
    let bear = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(&s, P0, &ROOT_OUT, vec![obj(bear)], Payment::from_pool()).is_err(),
        "a creature"
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROOT_OUT,
        vec![obj(ench)],
        Payment::from_pool(),
    ));
    assert!(in_gy(&s, P1, &CRYPTOLITH_RITE));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
}

#[test]
fn sage_of_ancient_lore_counts_hands_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER])
        .hand(P0, &[ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND, ISLAND])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let sage = bf(&s, P0, &SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER);
    assert_eq!((s.power(sage), s.toughness(sage)), (Some(2), Some(2)));
    // No spells last turn: it transforms; it counts every hand.
    let s = next_upkeep(&s);
    let w = bf(&s, P0, &SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER);
    assert_eq!((s.power(w), s.toughness(w)), (Some(5), Some(5)));
    assert!(s.has_keyword(w, Keyword::Vigilance) && s.has_keyword(w, Keyword::Trample));
    // Entering: draw a card.
    let s = Scenario::new()
        .hand(P0, &[SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER])
        .mana(P0, ManaType::Green, 5)
        .library(P0, &[ISLAND])
        .build();
    let s = resolve_all(&resolve_top(&cast(
        &s,
        P0,
        &SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

#[test]
fn sage_of_ancient_lore_transforms_back_after_two_spells() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, ISLAND, ISLAND])
        .hand(P1, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = bolt_face(&bolt_face(&s, P0), P0);
    let s = next_upkeep(&s);
    let sage = bf(&s, P0, &SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER);
    assert!(!s.has_keyword(sage, Keyword::Vigilance), "the front face");
}

#[test]
fn seasons_past_returns_cards_with_different_mana_values_and_goes_to_the_bottom() {
    let s = Scenario::new()
        .hand(P0, &[SEASONS_PAST])
        .graveyard(
            P0,
            &[BEAR_CUB, LIGHTNING_BOLT, MOUNTAIN, HULKING_DEVIL, BEAR_CUB],
        )
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Green, 6)
        .build();
    let s = resolve_top(&cast(&s, P0, &SEASONS_PAST, vec![], Payment::from_pool()));
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the choice: {other:?}"),
    };
    let named = |s: &GameState, name: &str| -> Vec<ObjectId> {
        cands
            .iter()
            .copied()
            .filter(|id| s.object(*id).unwrap().card.name == name)
            .collect()
    };
    let bears = named(&s, "Bear Cub");
    assert_eq!(bears.len(), 2);
    // Two cards with the same mana value are refused.
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: bears.clone(),
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let bolt_id = named(&s, "Lightning Bolt")[0];
    let devil = named(&s, "Hulking Devil")[0];
    let s = choose(&s, P0, vec![bears[0], bolt_id, devil]);
    assert_eq!(s.player(P0).hand.len(), 3);
    assert_eq!(s.player(P0).library.len(), 3);
    let bottom = *s.player(P0).library.last().unwrap();
    assert_eq!(s.object(bottom).unwrap().card.name, "Seasons Past");
}

#[test]
fn second_harvest_copies_each_token_you_control() {
    let s = Scenario::new()
        .hand(P0, &[SECOND_HARVEST])
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, clue())
        .permanent(P0, clue())
        .permanent(P1, clue())
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &SECOND_HARVEST, vec![], Payment::from_pool()));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 4);
    assert_eq!(tokens_named(&s, P1, "Clue Token").len(), 1);
    assert_eq!(
        s.find_all_on_battlefield(P0, &BEAR_CUB).len(),
        1,
        "no nontoken copies"
    );
}

#[test]
fn silverfur_partisan_makes_a_wolf_when_a_wolf_is_targeted_by_a_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SILVERFUR_PARTISAN, BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let wolf = bf(&s, P0, &SILVERFUR_PARTISAN);
    let bear = bf(&s, P0, &BEAR_CUB);
    // A Bear isn't a Wolf.
    let s2 = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(bear)],
        Payment::from_pool(),
    );
    assert_eq!(s2.stack.len(), 1, "no trigger");
    // A Wolf is: even an opponent's spell.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(wolf)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2, "the trigger above the Bolt");
    let s = resolve_all(&s);
    assert_eq!(tokens_named(&s, P0, "Wolf Token").len(), 1);
    assert!(in_gy(&s, P0, &SILVERFUR_PARTISAN), "3 damage kills the 2/2");
}

#[test]
fn silverfur_partisan_ignores_abilities_and_the_new_wolf_token() {
    let s = Scenario::new()
        .battlefield(P0, &[SILVERFUR_PARTISAN, ULRICHS_KINDRED])
        .hand(P0, &[RUSH_OF_ADRENALINE])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 4)
        .build();
    let k = bf(&s, P0, &ULRICHS_KINDRED);
    let wolf = bf(&s, P0, &SILVERFUR_PARTISAN);
    let s = resolve_all(&cast(
        &s,
        P0,
        &RUSH_OF_ADRENALINE,
        vec![obj(k)],
        Payment::from_pool(),
    ));
    assert_eq!(
        tokens_named(&s, P0, "Wolf Token").len(),
        1,
        "own spell on a Wolf"
    );
    let _ = wolf;
}

#[test]
fn solitary_hunter_transforms_and_back() {
    check_werewolf(&SOLITARY_HUNTER_ONE_OF_THE_PACK, 3, 5);
}

#[test]
fn soul_swallower_grows_with_delirium() {
    let setup = |yard: &[OracleId]| {
        Scenario::new()
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[SOUL_SWALLOWER])
            .graveyard(P0, yard)
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .build()
    };
    let s = setup(&FOUR_TYPES);
    let w = bf(&s, P0, &SOUL_SWALLOWER);
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_all(&s);
    assert_eq!(counters(&s, w), 3);
    assert!(s.has_keyword(w, Keyword::Trample));
    let s = setup(&FOUR_TYPES[..3]);
    let s = advance_until(&s, |s| s.turn.step == Step::Draw || !s.stack.is_empty());
    assert_eq!(s.turn.step, Step::Draw);
}

#[test]
fn stoic_builder_may_return_a_land() {
    let sc = || {
        Scenario::new()
            .hand(P0, &[STOIC_BUILDER])
            .graveyard(P0, &[MOUNTAIN, BEAR_CUB])
            .mana(P0, ManaType::Green, 3)
            .build()
    };
    let s = resolve_top(&cast(
        &sc(),
        P0,
        &STOIC_BUILDER,
        vec![],
        Payment::from_pool(),
    ));
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(bear)],
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a land card only"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(mountain)]));
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    // Declined.
    let s = resolve_top(&cast(
        &sc(),
        P0,
        &STOIC_BUILDER,
        vec![],
        Payment::from_pool(),
    ));
    let mountain = s.find_in_graveyard(P0, &MOUNTAIN).unwrap();
    let s = resolve_top(&choose_targets(&s, P0, vec![obj(mountain)]));
    let s = option(&s, P0, 0);
    assert!(in_gy(&s, P0, &MOUNTAIN));
}

#[test]
fn tireless_tracker_investigates_on_landfall_and_grows_when_a_clue_is_sacrificed() {
    let s = Scenario::new()
        .battlefield(P0, &[TIRELESS_TRACKER])
        .hand(P0, &[FOREST])
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let t = bf(&s, P0, &TIRELESS_TRACKER);
    let s = resolve_all(&play_land(&s, P0, &FOREST));
    let clues = tokens_named(&s, P0, "Clue Token");
    assert_eq!(clues.len(), 1);
    let i = ability_index(&s, clues[0], "Sacrifice");
    let s = resolve_all(&activate(&s, P0, clues[0], i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(counters(&s, t), 1);
    assert_eq!((s.power(t), s.toughness(t)), (Some(4), Some(3)));
}

#[test]
fn traverse_the_ulvenwald_searches_for_a_basic_land_or_with_delirium_a_creature() {
    let sc = |yard: &[OracleId]| {
        Scenario::new()
            .hand(P0, &[TRAVERSE_THE_ULVENWALD])
            .graveyard(P0, yard)
            .library(P0, &[BEAR_CUB, FOREST])
            .mana(P0, ManaType::Green, 1)
            .build()
    };
    let run = |s: &GameState| {
        let s = resolve_top(&cast(
            s,
            P0,
            &TRAVERSE_THE_ULVENWALD,
            vec![],
            Payment::from_pool(),
        ));
        let cands = match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::ChooseCards { candidates, .. },
                ..
            }) => candidates.clone(),
            other => panic!("expected the search: {other:?}"),
        };
        (s, cands)
    };
    let (s, cands) = run(&sc(&[]));
    assert_eq!(cands.len(), 1, "only the basic land");
    let s = choose(&s, P0, cands);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let (s, cands) = run(&sc(&FOUR_TYPES));
    assert_eq!(cands.len(), 2, "creature or land");
    let bear = cands
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

#[test]
fn ulvenwald_hydra_counts_lands_and_may_fetch_one() {
    let s = Scenario::new()
        .hand(P0, &[ULVENWALD_HYDRA])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[MOUNTAIN, BEAR_CUB])
        .build();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::Green, 6);
    let s = resolve_top(&cast(
        &s,
        P0,
        &ULVENWALD_HYDRA,
        vec![],
        Payment::from_pool(),
    ));
    let h = bf(&s, P0, &ULVENWALD_HYDRA);
    assert!(s.has_keyword(h, Keyword::Reach));
    assert_eq!(s.power(h), Some(6));
    let s = if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    };
    let s = option(&s, P0, 1);
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the search: {other:?}"),
    };
    assert_eq!(cands.len(), 1, "land cards only");
    let s = choose(&s, P0, cands);
    let m = bf(&s, P0, &MOUNTAIN);
    assert!(s.object(m).unwrap().tapped);
    assert_eq!(s.power(h), Some(7));
}

#[test]
fn ulvenwald_mysteries_investigates_for_nontoken_creatures_and_makes_soldiers() {
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_MYSTERIES, BEAR_CUB])
        .permanent(P0, clue())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_all(&bolt(&s, P0, obj(bear)));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 2, "one more");
    let c = tokens_named(&s, P0, "Clue Token")[0];
    let i = ability_index(&s, c, "Sacrifice");
    let s = resolve_all(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(tokens_named(&s, P0, "Human Soldier Token").len(), 1);
}

#[test]
fn ulvenwald_mysteries_ignores_token_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[ULVENWALD_MYSTERIES])
        .permanent(P0, clue())
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .library(P0, &[ISLAND, ISLAND])
        .build();
    let c = tokens_named(&s, P0, "Clue Token")[0];
    let i = ability_index(&s, c, "Sacrifice");
    let s = resolve_all(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let soldier = tokens_named(&s, P0, "Human Soldier Token")[0];
    let s = resolve_all(&bolt(&s, P0, obj(soldier)));
    assert!(tokens_named(&s, P0, "Human Soldier Token").is_empty());
    assert!(
        tokens_named(&s, P0, "Clue Token").is_empty(),
        "a token dying doesn't investigate"
    );
}

#[test]
fn vessel_of_nascency_digs_four_cards() {
    let s = Scenario::new()
        .battlefield(P0, &[VESSEL_OF_NASCENCY])
        .library(
            P0,
            &[LIGHTNING_BOLT, BURN_FROM_WITHIN, BEAR_CUB, FOREST, ISLAND],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let v = bf(&s, P0, &VESSEL_OF_NASCENCY);
    let i = ability_index(&s, v, "Reveal the top four");
    let s = resolve_top(&activate(&s, P0, v, i, vec![], Payment::from_pool()).unwrap());
    let cands = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => candidates.clone(),
        other => panic!("expected the choice: {other:?}"),
    };
    assert_eq!(
        cands.len(),
        2,
        "the Bear and the Forest, not the instant or sorcery"
    );
    let bear = cands
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Bear Cub")
        .unwrap();
    let s = choose(&s, P0, vec![bear]);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 4, "the Vessel and three more");
    assert_eq!(s.player(P0).library.len(), 1, "the fifth card stays");
}

#[test]
fn veteran_cathar_gives_a_human_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_CATHAR, BYWAY_COURIER, BEAR_CUB])
        .mana(P0, ManaType::White, 4)
        .build();
    let c = bf(&s, P0, &VETERAN_CATHAR);
    let human = bf(&s, P0, &BYWAY_COURIER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, c, "double strike");
    assert!(activate(&s, P0, c, i, vec![obj(bear)], Payment::from_pool()).is_err());
    let s = resolve_top(&activate(&s, P0, c, i, vec![obj(human)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(human, Keyword::DoubleStrike));
}

#[test]
fn watcher_in_the_web_blocks_many_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(
            P0,
            &[
                BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB, BEAR_CUB,
            ],
        )
        .battlefield(P1, &[WATCHER_IN_THE_WEB])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let bears = s.find_all_on_battlefield(P0, &BEAR_CUB);
    let w = bf(&s, P1, &WATCHER_IN_THE_WEB);
    assert!(s.has_keyword(w, Keyword::Reach));
    let s = advance_until(&attack(&s, P0, &bears, P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let block_n = |n: usize| {
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                bears[..n]
                    .iter()
                    .map(|a| BlockDeclaration {
                        blocker: w,
                        attacker: *a,
                    })
                    .collect(),
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_ok()
    };
    assert!(block_n(8), "eight attackers: one plus seven more");
    let s9 = block_n(1);
    assert!(s9);
}

#[test]
fn weirding_wood_investigates_and_taps_the_land_for_two_mana() {
    let s = Scenario::new()
        .hand(P0, &[WEIRDING_WOOD])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .build();
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = resolve_all(&cast(
        &s,
        P0,
        &WEIRDING_WOOD,
        vec![obj(forests[3])],
        Payment::tap(&forests[..3]),
    ));
    assert_eq!(tokens_named(&s, P0, "Clue Token").len(), 1);
    let s = act(
        &s,
        GameAction::activate(P0, forests[3], 1)
            .mana_choice(ManaType::Red)
            .build(),
    );
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 2);
}

/// Crawling Sensation: a land token isn't a card (rule 108.2b), nor the
/// first of the turn.
#[test]
fn crawling_sensation_ignores_tokens() {
    let token = CardDefinition::creature_token("Test Spirit", &[], &["Spirit"], 1, 1)
        .also_type(CardType::Land);
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[CRAWLING_SENSATION])
        .permanent(P0, token)
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .build();
    let token = s.permanents().find(|o| o.card.is_token).unwrap().id;
    let s = resolve_top(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(token)],
        Payment::from_pool(),
    ));
    assert!(s.object(token).is_none(), "it died");
    assert!(s.stack.is_empty() && s.pending.is_none());
    let s = Scenario::new()
        .battlefield(P0, &[DRYAD_ARBOR])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    let arbor = bf(&s, P0, &DRYAD_ARBOR);
    let s = resolve_all(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(arbor)],
        Payment::from_pool(),
    ));
    assert_eq!(tokens_named(&s, P0, "Insect Token").len(), 1);
}
