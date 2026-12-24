//! Behaviour tests for the white Battle for Zendikar (BFZ) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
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

/// Answers a pending trigger-target prompt with `targets`.
fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

// ----- Angel of Renewal -----

/// Angel of Renewal: counts the creatures you control as the ability
/// resolves, itself included.
#[test]
fn angel_of_renewal_gains_life_for_each_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ANGEL_OF_RENEWAL])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = settle(&cast_pool(&s, &ANGEL_OF_RENEWAL, vec![]));
    assert_eq!(
        life(&s, P0),
        23,
        "two Bears and the Angel; not the opposing one"
    );
}

// ----- Cliffside Lookout -----

#[test]
fn cliffside_lookout_pumps_only_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[CLIFFSIDE_LOOKOUT, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::White, 5)
        .build();
    let l = bf(&s, P0, &CLIFFSIDE_LOOKOUT);
    let i = ability_index(&s, l, "+1/+1");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(l), Some(2));
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &BEAR_CUB)), Some(2));
}

// ----- Courier Griffin -----

#[test]
fn courier_griffin_gains_two_life() {
    let s = Scenario::new()
        .hand(P0, &[COURIER_GRIFFIN])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_pool(&s, &COURIER_GRIFFIN, vec![]));
    assert_eq!(life(&s, P0), 22);
    assert!(s.has_keyword(bf(&s, P0, &COURIER_GRIFFIN), Keyword::Flying));
}

// ----- Emeria Shepherd -----

/// A Plains lets you choose the battlefield instead of the hand; any
/// other land only the hand; you may also decline.
#[test]
fn emeria_shepherd_returns_to_hand_or_battlefield_on_plains() {
    let build = |land: OracleId| {
        Scenario::new()
            .battlefield(P0, &[EMERIA_SHEPHERD])
            .hand(P0, &[land])
            .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
            .build()
    };
    // Plains: to the battlefield.
    let s = build(PLAINS);
    let s = play_land(&s, P0, &PLAINS);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 0);
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
    // Plains: to the hand.
    let s = build(PLAINS);
    let s = play_land(&s, P0, &PLAINS);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    // Forest: to the hand only.
    let s = build(FOREST);
    let s = play_land(&s, P0, &FOREST);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    // Declined.
    let s = build(FOREST);
    let s = play_land(&s, P0, &FOREST);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// "Nonland permanent card": an instant isn't a legal target.
#[test]
fn emeria_shepherd_cant_target_a_nonpermanent_card() {
    let s = Scenario::new()
        .battlefield(P0, &[EMERIA_SHEPHERD])
        .hand(P0, &[FOREST])
        .graveyard(P0, &[LIGHTNING_BOLT])
        .build();
    let s = play_land(&s, P0, &FOREST);
    assert!(
        s.stack.is_empty(),
        "no legal target: the trigger isn't put on the stack"
    );
}

// ----- Expedition Envoy, Fortified Rampart, Ghostly Sentinel, Kitesail Scout, Shadow Glider -----

#[test]
fn simple_creatures_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                EXPEDITION_ENVOY,
                FORTIFIED_RAMPART,
                GHOSTLY_SENTINEL,
                KITESAIL_SCOUT,
                SHADOW_GLIDER,
            ],
        )
        .build();
    assert_eq!(s.power(bf(&s, P0, &EXPEDITION_ENVOY)), Some(2));
    let r = bf(&s, P0, &FORTIFIED_RAMPART);
    assert!(s.has_keyword(r, Keyword::Defender));
    assert_eq!((s.power(r), s.toughness(r)), (Some(0), Some(6)));
    let g = bf(&s, P0, &GHOSTLY_SENTINEL);
    assert!(s.has_keyword(g, Keyword::Flying) && s.has_keyword(g, Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &KITESAIL_SCOUT), Keyword::Flying));
    assert!(s.has_keyword(bf(&s, P0, &SHADOW_GLIDER), Keyword::Flying));
}

// ----- Felidar Sovereign -----

#[test]
fn felidar_sovereign_wins_at_forty_life_only() {
    let build = |life: i32| {
        Scenario::new()
            .turn(2)
            .active_player(P1)
            .step(Step::End)
            .battlefield(P0, &[FELIDAR_SOVEREIGN])
            .life(P0, life)
            .unknown_library(P0, 30)
            .unknown_library(P1, 30)
            .build()
    };
    let to_upkeep = |s: &GameState| {
        advance_until(s, |s| {
            s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        })
    };
    let s = settle(&to_upkeep(&build(40)));
    assert_eq!(s.status, GameStatus::Finished { winner: Some(P0) });
    // 39 life: it doesn't even trigger.
    let s = build(39);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Draw);
    assert_eq!(s.status, GameStatus::InProgress);
    assert!(s.stack.is_empty());
}

#[test]
fn felidar_sovereign_checks_again_on_resolution() {
    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[FELIDAR_SOVEREIGN])
        .life(P0, 40)
        .unknown_library(P0, 30)
        .unknown_library(P1, 30)
        .build();
    let mut s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
    });
    s.player_mut(P0).life = 39;
    let s = settle(&s);
    assert_eq!(s.status, GameStatus::InProgress);
}

// ----- Gideon, Ally of Zendikar -----

#[test]
fn gideon_plus_one_becomes_an_indestructible_creature_that_takes_no_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_ALLY_OF_ZENDIKAR])
        .hand(P1, &[LIGHTNING_BOLT])
        .build();
    let g = bf(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR);
    let i = ability_index(&s, g, "becomes a 5/5");
    let mut s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(g), s.toughness(g)), (Some(5), Some(5)));
    let c = s.characteristics(g).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Planeswalker));
    for t in ["Human", "Soldier", "Ally"] {
        assert!(c.has_subtype(t), "{t}");
    }
    assert!(s.has_keyword(g, Keyword::Indestructible));
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::Loyalty), 5);
    // Damage to him is prevented: he keeps his loyalty.
    s.priority = Some(P1);
    s.player_mut(P1).mana_pool.add(ManaType::Red, 1);
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(g)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::Loyalty), 5);
    assert_eq!(s.object(g).unwrap().damage, 0);
}

#[test]
fn gideon_zero_makes_a_knight_ally() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_ALLY_OF_ZENDIKAR])
        .build();
    let g = bf(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR);
    let i = ability_index(&s, g, "Knight Ally");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    let k = tokens_named(&s, P0, "Knight Ally Token");
    assert_eq!(k.len(), 1);
    assert_eq!((s.power(k[0]), s.toughness(k[0])), (Some(2), Some(2)));
}

#[test]
fn gideon_minus_four_emblem_pumps_your_creatures_only() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_ALLY_OF_ZENDIKAR, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let g = bf(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR);
    let i = ability_index(&s, g, "emblem");
    let s = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        s.find_on_battlefield(P0, &GIDEON_ALLY_OF_ZENDIKAR)
            .is_none()
    );
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &BEAR_CUB)), Some(2));
}

// ----- Rally creatures -----

/// The Ally entering is cast with this much mana.
fn rally_position(rally: OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[rally, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXPEDITION_ENVOY, BEAR_CUB])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build()
}

fn rally_check(rally: OracleId, keyword: Keyword) {
    let s = rally_position(rally.clone());
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    // A non-Ally entering doesn't trigger it.
    let n = settle(&cast_pool(&s, &BEAR_CUB, vec![]));
    assert!(!n.has_keyword(cub, keyword), "non-Ally");
    // Another Ally entering does: your creatures (not theirs) gain it.
    let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
    assert!(s.has_keyword(cub, keyword));
    assert!(s.has_keyword(bf(&s, P0, &rally), keyword));
    assert!(s.has_keyword(bf(&s, P0, &EXPEDITION_ENVOY), keyword));
    assert!(!s.has_keyword(theirs, keyword));
}

#[test]
fn hero_of_goma_fada_gives_indestructible() {
    rally_check(HERO_OF_GOMA_FADA, Keyword::Indestructible);
}

#[test]
fn kor_bladewhirl_gives_first_strike() {
    rally_check(KOR_BLADEWHIRL, Keyword::FirstStrike);
}

#[test]
fn lantern_scout_gives_lifelink() {
    rally_check(LANTERN_SCOUT, Keyword::Lifelink);
}

#[test]
fn makindi_patrol_gives_vigilance() {
    rally_check(MAKINDI_PATROL, Keyword::Vigilance);
}

/// Rally also triggers on the creature itself entering.
#[test]
fn rally_triggers_when_the_creature_itself_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[LANTERN_SCOUT])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast_pool(&s, &LANTERN_SCOUT, vec![]));
    assert!(s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Lifelink));
    assert!(s.has_keyword(bf(&s, P0, &LANTERN_SCOUT), Keyword::Lifelink));
}

/// An Ally entering under an opponent's control doesn't trigger it.
#[test]
fn rally_ignores_an_opponents_ally() {
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[LANTERN_SCOUT, BEAR_CUB])
        .hand(P1, &[EXPEDITION_ENVOY])
        .mana(P1, ManaType::White, 1)
        .build();
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &EXPEDITION_ENVOY,
        vec![],
        Payment::from_pool(),
    ));
    assert!(!s.has_keyword(bf(&s, P0, &BEAR_CUB), Keyword::Lifelink));
}

#[test]
fn kor_entanglers_taps_a_creature_an_opponent_controls() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[KOR_ENTANGLERS])
        .mana(P0, ManaType::White, 5)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &KOR_ENTANGLERS, vec![]));
    let s = targets(&s, vec![obj(theirs)]);
    let s = settle(&s);
    assert!(s.object(theirs).unwrap().tapped);
    assert!(!s.object(bf(&s, P0, &BEAR_CUB)).unwrap().tapped);
}

// ----- Kor Castigator -----

#[test]
fn kor_castigator_cant_be_blocked_by_eldrazi_scions_only() {
    let scion = CardDefinition::creature(
        OracleId::new("bfz-w-scion"),
        "Test Scion",
        "{0}",
        &["Eldrazi", "Scion"],
        1,
        1,
    );
    let drone = CardDefinition::creature(
        OracleId::new("bfz-w-eldrazi"),
        "Test Eldrazi",
        "{0}",
        &["Eldrazi"],
        1,
        1,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOR_CASTIGATOR])
        .permanent(P1, scion)
        .permanent(P1, drone)
        .build();
    let k = bf(&s, P0, &KOR_CASTIGATOR);
    let scion = s.find_on_battlefield_named(P1, "Test Scion").unwrap();
    let drone = s.find_on_battlefield_named(P1, "Test Eldrazi").unwrap();
    let s = advance_until(&attack(&s, P0, &[k], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: scion,
                attacker: k,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err(), "a Scion can't block it");
    let s = block(&s, P1, drone, k);
    assert!(s.pending.is_none() || !matches!(s.pending, Some(Decision::DeclareBlockers { .. })));
}

// ----- Lithomancer's Focus -----

#[test]
fn lithomancers_focus_pumps_and_prevents_damage_from_colorless_sources_only() {
    let colorless = CardDefinition::creature(
        OracleId::new("bfz-w-colorless"),
        "Test Drone",
        "{0}",
        &["Eldrazi"],
        3,
        3,
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P1, colorless)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LITHOMANCERS_FOCUS])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &LITHOMANCERS_FOCUS, vec![obj(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    // Blocked by the colorless creature: it deals no damage; the green
    // Bear's damage is dealt.
    let drone = s.find_on_battlefield_named(P1, "Test Drone").unwrap();
    let other = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(&attack(&s, P0, &[cub], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = act(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![
                BlockDeclaration {
                    blocker: drone,
                    attacker: cub,
                },
                BlockDeclaration {
                    blocker: other,
                    attacker: cub,
                },
            ],
        )
        .build(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    let c = s.object(cub);
    assert_eq!(c.map(|o| o.damage), Some(2), "only the green Bear's damage");
}

// ----- Ondu Greathorn -----

#[test]
fn ondu_greathorn_gets_plus_two_on_landfall() {
    let s = Scenario::new()
        .battlefield(P0, &[ONDU_GREATHORN])
        .hand(P0, &[FOREST])
        .build();
    let g = bf(&s, P0, &ONDU_GREATHORN);
    assert!(s.has_keyword(g, Keyword::FirstStrike));
    let s = settle(&play_land(&s, P0, &FOREST));
    assert_eq!((s.power(g), s.toughness(g)), (Some(4), Some(5)));
}

#[test]
fn ondu_greathorn_ignores_an_opponents_land() {
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[ONDU_GREATHORN])
        .hand(P1, &[FOREST])
        .build();
    s.priority = Some(P1);
    let s = settle(&play_land(&s, P1, &FOREST));
    assert_eq!(s.power(bf(&s, P0, &ONDU_GREATHORN)), Some(2));
}

// ----- Quarantine Field -----

#[test]
fn quarantine_field_exiles_up_to_x_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB, FOREST])
        .hand(P0, &[QUARANTINE_FIELD, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let forest = bf(&s, P1, &FOREST);
    let s = cast_x(&s, P0, &QUARANTINE_FIELD, vec![], 2, Payment::from_pool());
    let s = resolve_top(&s);
    let qf = bf(&s, P0, &QUARANTINE_FIELD);
    assert_eq!(
        s.object(qf)
            .unwrap()
            .counter(&CounterKind::Named("isolation".into())),
        2
    );
    // Lands aren't legal targets; two nonland permanents are.
    let s = targets(&s, vec![obj(bears[0]), obj(bears[1])]);
    let s = settle(&s);
    assert_eq!(
        s.permanents().filter(|o| o.card.name == "Bear Cub").count(),
        0
    );
    assert!(s.object(forest).is_some());
    // It leaves: both return.
    let d = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let mut s = s;
    s.player_mut(P0).mana_pool.add(ManaType::White, 2);
    let s = settle(&cast_from(&s, P0, d, vec![obj(qf)], Payment::from_pool()).unwrap());
    assert_eq!(
        s.permanents().filter(|o| o.card.name == "Bear Cub").count(),
        2
    );
}

#[test]
fn quarantine_field_with_x_zero_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[QUARANTINE_FIELD])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast_x(
        &s,
        P0,
        &QUARANTINE_FIELD,
        vec![],
        0,
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

// ----- Retreat to Emeria -----

#[test]
fn retreat_to_emeria_landfall_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RETREAT_TO_EMERIA, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[FOREST])
            .build()
    };
    let s = play_land(&build(), P0, &FOREST);
    let s = settle(&option(&s, P0, 0));
    let k = tokens_named(&s, P0, "Kor Ally Token");
    assert_eq!(k.len(), 1);
    assert_eq!((s.power(k[0]), s.toughness(k[0])), (Some(1), Some(1)));
    let s = play_land(&build(), P0, &FOREST);
    let s = settle(&option(&s, P0, 1));
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(3));
    assert_eq!(s.power(bf(&s, P1, &BEAR_CUB)), Some(2));
}

// ----- Roil's Retribution -----

#[test]
fn roils_retribution_divides_five_damage_among_combatants() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[ROILS_RETRIBUTION])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = advance_until(&attack(&s, P0, &[mine], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P1, theirs[0], mine);
    // Not in combat: the unblocking Bear isn't a legal target.
    assert!(
        try_cast(
            &s,
            P0,
            &ROILS_RETRIBUTION,
            vec![obj(theirs[1]); 5],
            Payment::tap(&lands)
        )
        .is_err()
    );
    // Three to the blocker, two to the attacker.
    let s = settle(&cast(
        &s,
        P0,
        &ROILS_RETRIBUTION,
        vec![
            obj(theirs[0]),
            obj(theirs[0]),
            obj(theirs[0]),
            obj(mine),
            obj(mine),
        ],
        Payment::tap(&lands),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Serene Steward -----

#[test]
fn serene_steward_pays_w_for_a_counter_when_you_gain_life() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[SERENE_STEWARD, BEAR_CUB])
            .hand(P0, &[COURIER_GRIFFIN])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let s = build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &COURIER_GRIFFIN, vec![]));
    let s = resolve_top(&s); // the Griffin's trigger: gain 2
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    // Declined.
    let s = build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &COURIER_GRIFFIN, vec![]));
    let s = resolve_top(&s);
    let s = targets(&s, vec![obj(cub)]);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    let s = settle(&s);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

// ----- Stone Haven Medic -----

#[test]
fn stone_haven_medic_gains_one_life() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_HAVEN_MEDIC])
        .mana(P0, ManaType::White, 1)
        .build();
    let m = bf(&s, P0, &STONE_HAVEN_MEDIC);
    let i = ability_index(&s, m, "gain 1 life");
    let s = settle(&activate(&s, P0, m, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P0), 21);
    assert!(s.object(m).unwrap().tapped);
}

// ----- Tandem Tactics -----

#[test]
fn tandem_tactics_pumps_up_to_two_and_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TANDEM_TACTICS])
        .mana(P0, ManaType::White, 2)
        .build();
    let mine: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let s = settle(&cast_pool(
        &s,
        &TANDEM_TACTICS,
        vec![obj(mine[0]), obj(mine[1])],
    ));
    assert_eq!((s.power(mine[0]), s.toughness(mine[0])), (Some(3), Some(4)));
    assert_eq!((s.power(mine[1]), s.toughness(mine[1])), (Some(3), Some(4)));
    assert_eq!(life(&s, P0), 22);
}

/// Ruling: with no targets it still gains 2 life; with targets that all
/// became illegal it doesn't resolve.
#[test]
fn tandem_tactics_with_no_targets_still_gains_life() {
    let s = Scenario::new()
        .hand(P0, &[TANDEM_TACTICS])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = settle(&cast_pool(&s, &TANDEM_TACTICS, vec![]));
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn tandem_tactics_fizzles_if_every_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[TANDEM_TACTICS])
        .hand(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 2)
        .mana(P1, ManaType::Red, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let mut s = cast_pool(&s, &TANDEM_TACTICS, vec![obj(cub)]);
    s.priority = Some(P1);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(cub)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    assert_eq!(life(&s, P0), 20);
}

// ----- Unified Front -----

#[test]
fn unified_front_makes_a_token_per_color_spent() {
    let s = Scenario::new()
        .hand(P0, &[UNIFIED_FRONT])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&cast_pool(&s, &UNIFIED_FRONT, vec![]));
    assert_eq!(tokens_named(&s, P0, "Kor Ally Token").len(), 3);
    let s = Scenario::new()
        .hand(P0, &[UNIFIED_FRONT])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_pool(&s, &UNIFIED_FRONT, vec![]));
    assert_eq!(tokens_named(&s, P0, "Kor Ally Token").len(), 1);
}

// ----- Rulings -----

/// Ruling: if Quarantine Field leaves the battlefield before its enters
/// ability resolves, nothing is exiled.
#[test]
fn quarantine_field_removed_in_response_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[QUARANTINE_FIELD, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &QUARANTINE_FIELD,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s = targets(&s, vec![obj(cub)]);
    let qf = bf(&s, P0, &QUARANTINE_FIELD);
    let d = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let s = settle(&cast_from(&s, P0, d, vec![obj(qf)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Ruling: Gideon's +1 doesn't count as a creature entering (rally doesn't
/// trigger), but his 0 ability's Knight Ally does trigger it.
#[test]
fn gideon_plus_one_doesnt_trigger_rally_but_the_knight_token_does() {
    let s = Scenario::new()
        .battlefield(P0, &[GIDEON_ALLY_OF_ZENDIKAR, LANTERN_SCOUT])
        .build();
    let g = bf(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR);
    let scout = bf(&s, P0, &LANTERN_SCOUT);
    let i = ability_index(&s, g, "becomes a 5/5");
    let t = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(!t.has_keyword(scout, Keyword::Lifelink));
    let i = ability_index(&s, g, "Knight Ally");
    let t = settle(&activate(&s, P0, g, i, vec![], Payment::from_pool()).unwrap());
    assert!(t.has_keyword(scout, Keyword::Lifelink));
}

/// Ruling: if some targets of Roil's Retribution become illegal, the
/// original division applies and the legal ones still take their damage.
#[test]
fn roils_retribution_still_hits_the_legal_targets() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROILS_RETRIBUTION])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let lands: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.name == "Plains")
        .map(|o| o.id)
        .collect();
    let mine: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .map(|o| o.id)
        .collect();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = advance_until(
        &act(
            &s,
            GameAction::declare_attackers(
                P0,
                mine.iter()
                    .map(|a| AttackDeclaration {
                        attacker: *a,
                        target: AttackTarget::Player(P1),
                    })
                    .collect(),
            )
            .build(),
        ),
        |s| matches!(s.pending, Some(Decision::DeclareBlockers { .. })),
    );
    let s = block(&s, P1, theirs, mine[0]);
    let s = cast(
        &s,
        P0,
        &ROILS_RETRIBUTION,
        vec![
            obj(mine[1]),
            obj(mine[1]),
            obj(theirs),
            obj(theirs),
            obj(theirs),
        ],
        Payment::tap(&lands),
    );
    // In response, the blocker is killed: its three points are lost.
    let mut s = s;
    s.priority = Some(P1);
    let mountain = bf(&s, P1, &MOUNTAIN);
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![obj(theirs)],
        Payment::tap(&[mountain]),
    );
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_in_graveyard(P0, &BEAR_CUB).is_some(),
        "two points killed the other attacker"
    );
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

/// Sheer Drop: destroy target tapped creature; awakened, the land becomes
/// a 3/3.
#[test]
fn sheer_drop_awakens_a_land() {
    let s = Scenario::new()
        .hand(P0, &[SHEER_DROP])
        .battlefield(P0, &[PLAINS])
        .battlefield_tapped(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 6)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let land = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast_awakened(
        &s,
        &SHEER_DROP,
        vec![Target::Object(bears), Target::Object(land)],
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_awakened(&s, land, 3);
}

/// Planar Outburst: destroy all nonland creatures; the awakened land, a
/// creature only once the destruction is done, survives as a 4/4.
#[test]
fn planar_outburst_spares_the_awakened_land() {
    let s = Scenario::new()
        .hand(P0, &[PLANAR_OUTBURST])
        .battlefield(P0, &[PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 8)
        .build();
    let land = s.find_on_battlefield(P0, &PLAINS).unwrap();
    let s = cast_awakened(&s, &PLANAR_OUTBURST, vec![Target::Object(land)]);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_awakened(&s, land, 4);
}

/// Planar Outburst for its mana cost has no target.
#[test]
fn planar_outburst_without_awaken() {
    let s = Scenario::new()
        .hand(P0, &[PLANAR_OUTBURST])
        .battlefield(P0, &[PLAINS])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PLANAR_OUTBURST,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    let land = s.find_on_battlefield(P0, &PLAINS).unwrap();
    assert!(!s.characteristics(land).unwrap().is_creature());
}

/// Encircling Fissure: combat damage the target opponent's creatures would
/// deal this turn is prevented.
#[test]
fn encircling_fissure_prevents_their_combat_damage() {
    let s = Scenario::new()
        .hand(P1, &[ENCIRCLING_FISSURE])
        .mana(P1, ManaType::White, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = s;
    s.object_mut(bears).unwrap().summoning_sick = false;
    s.priority = Some(P1);
    let s = resolve_top(&cast(
        &s,
        P1,
        &ENCIRCLING_FISSURE,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 20);
}

/// Ondu Rising: whenever a creature attacks this turn, it gains lifelink.
#[test]
fn ondu_rising_gives_attackers_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[ONDU_RISING])
        .mana(P0, ManaType::White, 2)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = resolve_top(&cast(&s, P0, &ONDU_RISING, vec![], Payment::from_pool()));
    s.object_mut(bears).unwrap().summoning_sick = false;
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[bears], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(bears, Keyword::Lifelink));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!((s.player(P0).life, s.player(P1).life), (22, 18));
}

/// Roil's Retribution: "5 damage divided as you choose among any number of
/// target attacking or blocking creatures". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total: it may be cast with no
/// targets.
#[test]
fn roils_retribution_may_have_no_targets() {
    let s = Scenario::new()
        .hand(P0, &[ROILS_RETRIBUTION])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROILS_RETRIBUTION,
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &ROILS_RETRIBUTION).is_some(),
        "it resolved"
    );
}
