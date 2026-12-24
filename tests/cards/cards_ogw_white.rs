//! Behaviour tests for the white Oath of the Gatewatch (OGW) cards.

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

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn tap_ally(ally: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(vec![ally])],
        ..Payment::default()
    }
}

fn targets_p0(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn plains(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == "Plains")
        .map(|o| o.id)
        .collect()
}

fn ally(name: &str, cost: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("ogw-w-{name}")),
        name,
        cost,
        &["Human", "Ally"],
        1,
        1,
    )
}

// ----- Affa Protector, Makindi Aeronaut -----

#[test]
fn affa_protector_and_makindi_aeronaut_have_their_keywords() {
    let s = Scenario::new()
        .battlefield(P0, &[AFFA_PROTECTOR, MAKINDI_AERONAUT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &AFFA_PROTECTOR), Keyword::Vigilance));
    assert!(s.has_keyword(bf(&s, P0, &MAKINDI_AERONAUT), Keyword::Flying));
}

// ----- Allied Reinforcements -----

#[test]
fn allied_reinforcements_makes_two_knight_allies() {
    let s = Scenario::new()
        .hand(P0, &[ALLIED_REINFORCEMENTS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = settle(&cast_pool(&s, &ALLIED_REINFORCEMENTS, vec![]));
    let k = tokens_named(&s, P0, "Knight Ally Token");
    assert_eq!(k.len(), 2);
    assert_eq!((s.power(k[0]), s.toughness(k[0])), (Some(2), Some(2)));
}

// ----- Call the Gatewatch -----

#[test]
fn call_the_gatewatch_finds_a_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[CALL_THE_GATEWATCH])
        .library(P0, &[BEAR_CUB, GIDEON_ALLY_OF_ZENDIKAR, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let g = find_in_library(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR).unwrap();
    let s = resolve_top(&cast_pool(&s, &CALL_THE_GATEWATCH, vec![]));
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![g])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &GIDEON_ALLY_OF_ZENDIKAR).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
}

#[test]
fn call_the_gatewatch_with_no_planeswalker_finds_nothing() {
    let s = Scenario::new()
        .hand(P0, &[CALL_THE_GATEWATCH])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let s = settle(&cast_pool(&s, &CALL_THE_GATEWATCH, vec![]));
    assert!(s.player(P0).hand.is_empty());
}

// ----- General Tazri -----

#[test]
fn general_tazri_searches_for_an_ally_creature() {
    let build = || {
        Scenario::new()
            .hand(P0, &[GENERAL_TAZRI])
            .library(P0, &[BEAR_CUB, EXPEDITION_ENVOY, FOREST])
            .mana(P0, ManaType::White, 5)
            .build()
    };
    let s = build();
    let envoy = find_in_library(&s, P0, &EXPEDITION_ENVOY).unwrap();
    let s = resolve_top(&cast_pool(&s, &GENERAL_TAZRI, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = choose(&s, P0, vec![envoy]);
    assert!(s.find_in_hand(P0, &EXPEDITION_ENVOY).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    // Declined.
    let s = build();
    let s = resolve_top(&cast_pool(&s, &GENERAL_TAZRI, vec![]));
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &EXPEDITION_ENVOY).is_none());
}

#[test]
fn general_tazri_pumps_allies_by_the_colors_among_them() {
    let s = Scenario::new()
        .battlefield(P0, &[GENERAL_TAZRI, BEAR_CUB])
        .permanent(P0, ally("Blue Ally", "{U}"))
        .battlefield(P1, &[EXPEDITION_ENVOY])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let t = bf(&s, P0, &GENERAL_TAZRI);
    let blue = s.find_on_battlefield_named(P0, "Blue Ally").unwrap();
    let i = ability_index(&s, t, "number of colors");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    // White and blue Allies: +2/+2 each; the Bear and their Ally aren't.
    assert_eq!(s.power(t), Some(5));
    assert_eq!(s.power(blue), Some(3));
    assert_eq!(s.power(bf(&s, P0, &BEAR_CUB)), Some(2));
    assert_eq!(s.power(bf(&s, P1, &EXPEDITION_ENVOY)), Some(2));
}

// ----- Immolating Glare, Searing Light -----

fn attacked(s: &GameState, attacker: ObjectId) -> GameState {
    advance_until(&attack(s, P0, &[attacker], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

#[test]
fn immolating_glare_destroys_only_an_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .hand(P1, &[IMMOLATING_GLARE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .build();
    let ids: Vec<ObjectId> = s.permanents().map(|o| o.id).collect();
    let mut s = attacked(&s, ids[0]);
    s.priority = Some(P1);
    s.pending = None;
    // The non-attacking Bear isn't a legal target.
    let lands = plains(&s, P1);
    assert!(
        try_cast(
            &s,
            P1,
            &IMMOLATING_GLARE,
            vec![obj(ids[1])],
            Payment::tap(&lands)
        )
        .is_err()
    );
    let s = settle(&cast(
        &s,
        P1,
        &IMMOLATING_GLARE,
        vec![obj(ids[0])],
        Payment::tap(&lands),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.object(ids[1]).is_some());
}

#[test]
fn searing_light_destroys_small_attackers_and_blockers_only() {
    let big = CardDefinition::creature(
        OracleId::new("ogw-w-big"),
        "Test Big",
        "{0}",
        &["Beast"],
        3,
        3,
    );
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, big)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[SEARING_LIGHT, SEARING_LIGHT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .build();
    let lands = plains(&s, P1);
    let cub = bf(&s, P0, &BEAR_CUB);
    let big = s.find_on_battlefield_named(P0, "Test Big").unwrap();
    let blocker = bf(&s, P1, &BEAR_CUB);
    let declare = |id| AttackDeclaration {
        attacker: id,
        target: AttackTarget::Player(P1),
    };
    let s = advance_until(
        &act(
            &s,
            GameAction::declare_attackers(P0, vec![declare(cub), declare(big)]).build(),
        ),
        |s| matches!(s.pending, Some(Decision::DeclareBlockers { .. })),
    );
    let mut s = block(&s, P1, blocker, cub);
    s.priority = Some(P1);
    // Power 3 is too big.
    assert!(
        try_cast(
            &s,
            P1,
            &SEARING_LIGHT,
            vec![obj(big)],
            Payment::tap(&lands[..1])
        )
        .is_err()
    );
    // A blocking creature with power 2 is fine.
    let s = settle(&cast(
        &s,
        P1,
        &SEARING_LIGHT,
        vec![obj(blocker)],
        Payment::tap(&lands[..1]),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // And so is the attacking one.
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &SEARING_LIGHT,
        vec![obj(cub)],
        Payment::tap(&lands[1..]),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

// ----- Iona's Blessing -----

#[test]
fn ionas_blessing_pumps_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[IONAS_BLESSING])
        .mana(P0, ManaType::White, 4)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &IONAS_BLESSING, vec![obj(cub)]));
    assert_eq!((s.power(cub), s.toughness(cub)), (Some(4), Some(4)));
    assert!(s.has_keyword(cub, Keyword::Vigilance));
}

#[test]
fn ionas_blessing_lets_the_creature_block_an_additional_creature() {
    let build = |blessed: bool| {
        let sc = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB]);
        if blessed {
            sc.attached(P1, &IONAS_BLESSING, P1, &BEAR_CUB).build()
        } else {
            sc.build()
        }
    };
    let try_double_block = |blessed: bool| {
        let s = build(blessed);
        let mine: Vec<ObjectId> = s
            .permanents()
            .filter(|o| o.controller == P0)
            .map(|o| o.id)
            .collect();
        let blocker = bf(&s, P1, &BEAR_CUB);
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
        let both = GameAction::declare_blockers(
            P1,
            mine.iter()
                .map(|a| BlockDeclaration {
                    blocker,
                    attacker: *a,
                })
                .collect(),
        )
        .build();
        apply(&s, both, &ApplyFlags::NONE).is_ok()
    };
    assert!(try_double_block(true));
    assert!(!try_double_block(false));
}

// ----- Isolation Zone -----

#[test]
fn isolation_zone_exiles_until_it_leaves() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ISOLATION_ZONE, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ISOLATION_ZONE, vec![]));
    // Your own creature isn't a legal target.
    let refused = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![obj(mine)],
        },
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
    let s = targets_p0(&s, vec![obj(theirs)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
    let zone = bf(&s, P0, &ISOLATION_ZONE);
    let d = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let s = settle(&cast_from(&s, P0, d, vec![obj(zone)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

#[test]
fn isolation_zone_can_exile_an_enchantment() {
    let s = Scenario::new()
        .battlefield(P1, &[RETREAT_TO_EMERIA])
        .hand(P0, &[ISOLATION_ZONE])
        .mana(P0, ManaType::White, 4)
        .build();
    let e = bf(&s, P1, &RETREAT_TO_EMERIA);
    let s = resolve_top(&cast_pool(&s, &ISOLATION_ZONE, vec![]));
    let s = targets_p0(&s, vec![obj(e)]);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P1, &RETREAT_TO_EMERIA).is_none());
}

// ----- Kor Scythemaster -----

#[test]
fn kor_scythemaster_has_first_strike_only_while_attacking() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[KOR_SCYTHEMASTER])
        .build();
    let k = bf(&s, P0, &KOR_SCYTHEMASTER);
    assert!(!s.has_keyword(k, Keyword::FirstStrike));
    let s = attack(&s, P0, &[k], P1);
    assert!(s.has_keyword(k, Keyword::FirstStrike));
}

// ----- Kor Sky Climber -----

#[test]
fn kor_sky_climber_gains_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[KOR_SKY_CLIMBER])
        .mana(P0, ManaType::White, 2)
        .build();
    let k = bf(&s, P0, &KOR_SKY_CLIMBER);
    assert!(!s.has_keyword(k, Keyword::Flying));
    let i = ability_index(&s, k, "gains flying");
    let s = settle(&activate(&s, P0, k, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(k, Keyword::Flying));
}

// ----- Linvala, the Preserver -----

fn linvala(p1_life: i32, p0_bears: usize, p1_bears: usize) -> GameState {
    let mut sc = Scenario::new()
        .hand(P0, &[LINVALA_THE_PRESERVER])
        .mana(P0, ManaType::White, 6)
        .life(P1, p1_life);
    for _ in 0..p0_bears {
        sc = sc.battlefield(P0, &[BEAR_CUB]);
    }
    for _ in 0..p1_bears {
        sc = sc.battlefield(P1, &[BEAR_CUB]);
    }
    settle(&cast_pool(&sc.build(), &LINVALA_THE_PRESERVER, vec![]))
}

#[test]
fn linvala_gains_life_and_makes_an_angel_when_behind() {
    let s = linvala(25, 0, 2);
    assert_eq!(life(&s, P0), 25);
    let a = tokens_named(&s, P0, "Angel Token");
    assert_eq!(a.len(), 1);
    assert!(s.has_keyword(a[0], Keyword::Flying));
}

#[test]
fn linvala_does_nothing_when_not_behind() {
    // Equal life, and equal creatures (Linvala herself is one).
    let s = linvala(20, 0, 1);
    assert_eq!(life(&s, P0), 20);
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
}

#[test]
fn linvala_the_two_triggers_are_independent() {
    let s = linvala(25, 3, 0);
    assert_eq!(life(&s, P0), 25);
    assert!(tokens_named(&s, P0, "Angel Token").is_empty());
    let s = linvala(20, 0, 3);
    assert_eq!(life(&s, P0), 20);
    assert_eq!(tokens_named(&s, P0, "Angel Token").len(), 1);
}

// ----- Munda's Vanguard and the other cohort cards -----

fn cohort(source: &OracleId, partner: Option<CardDefinition>, extra: &[OracleId]) -> GameState {
    let mut sc = Scenario::new()
        .battlefield(P0, std::slice::from_ref(source))
        .battlefield(P0, extra)
        .battlefield(P1, &[BEAR_CUB]);
    if let Some(p) = partner {
        sc = sc.permanent(P0, p);
    }
    sc.build()
}

fn activate_cohort(
    s: &GameState,
    source: ObjectId,
    fragment: &str,
    ally: Option<ObjectId>,
    t: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, source, fragment);
    let payment = match ally {
        Some(a) => tap_ally(a),
        None => Payment::default(),
    };
    activate(s, P0, source, i, t, payment)
}

#[test]
fn mundas_vanguard_puts_a_counter_on_each_creature_you_control() {
    let s = cohort(&MUNDAS_VANGUARD, Some(ally("Partner", "{W}")), &[BEAR_CUB]);
    let v = bf(&s, P0, &MUNDAS_VANGUARD);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let s = settle(&activate_cohort(&s, v, "+1/+1 counter", Some(p), vec![]).unwrap());
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!(counters(v), 1);
    assert_eq!(counters(p), 1);
    assert_eq!(counters(bf(&s, P0, &BEAR_CUB)), 1);
    assert_eq!(counters(bf(&s, P1, &BEAR_CUB)), 0);
    assert!(s.object(v).unwrap().tapped && s.object(p).unwrap().tapped);
}

#[test]
fn cohort_needs_another_untapped_ally() {
    let s = cohort(&ONDU_WAR_CLERIC, None, &[BEAR_CUB]);
    let c = bf(&s, P0, &ONDU_WAR_CLERIC);
    let cub = bf(&s, P0, &BEAR_CUB);
    // The Bear isn't an Ally, and the Cleric can't be tapped for both costs.
    assert!(activate_cohort(&s, c, "gain 2 life", Some(cub), vec![]).is_err());
    assert!(activate_cohort(&s, c, "gain 2 life", Some(c), vec![]).is_err());
    // A tapped Ally can't be tapped again.
    let s = Scenario::new()
        .battlefield(P0, &[ONDU_WAR_CLERIC])
        .permanent_tapped(P0, ally("Tired", "{W}"))
        .build();
    let c = bf(&s, P0, &ONDU_WAR_CLERIC);
    let t = s.find_on_battlefield_named(P0, "Tired").unwrap();
    assert!(activate_cohort(&s, c, "gain 2 life", Some(t), vec![]).is_err());
}

#[test]
fn ondu_war_cleric_gains_two_life() {
    let s = cohort(&ONDU_WAR_CLERIC, Some(ally("Partner", "{W}")), &[]);
    let c = bf(&s, P0, &ONDU_WAR_CLERIC);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let s = settle(&activate_cohort(&s, c, "gain 2 life", Some(p), vec![]).unwrap());
    assert_eq!(life(&s, P0), 22);
}

#[test]
fn spawnbinder_mage_taps_target_creature() {
    let s = cohort(&SPAWNBINDER_MAGE, Some(ally("Partner", "{W}")), &[]);
    let m = bf(&s, P0, &SPAWNBINDER_MAGE);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&activate_cohort(&s, m, "Tap target", Some(p), vec![obj(theirs)]).unwrap());
    assert!(s.object(theirs).unwrap().tapped);
}

#[test]
fn stoneforge_acolyte_finds_an_equipment_and_bottoms_the_rest() {
    let s = Scenario::new()
        .battlefield(P0, &[STONEFORGE_ACOLYTE])
        .permanent(P0, ally("Partner", "{W}"))
        .library(P0, &[BEAR_CUB, SHORT_SWORD, FOREST, PLAINS, ISLAND])
        .build();
    let a = bf(&s, P0, &STONEFORGE_ACOLYTE);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let sword = find_in_library(&s, P0, &SHORT_SWORD).unwrap();
    let s = activate_cohort(&s, a, "top four", Some(p), vec![]).unwrap();
    let s = resolve_top(&s);
    let s = choose(&s, P0, vec![sword]);
    let s = match s.pending.clone() {
        Some(Decision::EffectChoice {
            choice: EffectChoice::OrderCards { cards, .. },
            ..
        }) => choose(&s, P0, cards),
        other => panic!("expected the order of the rest, got {other:?}"),
    };
    assert!(s.find_in_hand(P0, &SHORT_SWORD).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_none());
    // The fifth card is now on top; the other three went to the bottom.
    assert_eq!(s.player(P0).library.len(), 4);
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Island");
}

// ----- Oath of Gideon -----

#[test]
fn oath_of_gideon_makes_two_kor_allies_and_adds_loyalty() {
    let s = Scenario::new()
        .hand(P0, &[OATH_OF_GIDEON, GIDEON_ALLY_OF_ZENDIKAR])
        .mana(P0, ManaType::White, 7)
        .build();
    let s = settle(&cast_pool(&s, &OATH_OF_GIDEON, vec![]));
    assert_eq!(tokens_named(&s, P0, "Kor Ally Token").len(), 2);
    let s = settle(&cast_pool(&s, &GIDEON_ALLY_OF_ZENDIKAR, vec![]));
    let g = bf(&s, P0, &GIDEON_ALLY_OF_ZENDIKAR);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::Loyalty), 5);
}

#[test]
fn oath_of_gideon_doesnt_help_an_opponents_planeswalker() {
    let mut s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OATH_OF_GIDEON])
        .hand(P1, &[GIDEON_ALLY_OF_ZENDIKAR])
        .mana(P1, ManaType::White, 4)
        .build();
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &GIDEON_ALLY_OF_ZENDIKAR,
        vec![],
        Payment::from_pool(),
    ));
    let g = bf(&s, P1, &GIDEON_ALLY_OF_ZENDIKAR);
    assert_eq!(s.object(g).unwrap().counter(&CounterKind::Loyalty), 4);
}

// ----- Steppe Glider -----

#[test]
fn steppe_glider_targets_only_creatures_with_a_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[STEPPE_GLIDER, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::White, 4)
        .build();
    let g = bf(&s, P0, &STEPPE_GLIDER);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, g, "gains flying and vigilance");
    // The Glider itself has no counter.
    assert!(activate(&s, P0, g, i, vec![obj(g)], Payment::from_pool()).is_err());
    let s = settle(&activate(&s, P0, g, i, vec![obj(cub)], Payment::from_pool()).unwrap());
    assert!(s.has_keyword(cub, Keyword::Flying) && s.has_keyword(cub, Keyword::Vigilance));
}

// ----- Stone Haven Outfitter -----

#[test]
fn stone_haven_outfitter_pumps_equipped_creatures_and_draws_when_one_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_HAVEN_OUTFITTER, BEAR_CUB, BEAR_CUB])
        .attached(P0, &SHORT_SWORD, P0, &BEAR_CUB)
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 3)
        .unknown_library(P0, 5)
        .build();
    let sword = bf(&s, P0, &SHORT_SWORD);
    let equipped = s
        .object(sword)
        .unwrap()
        .attached_to
        .expect("an equipped Bear");
    let plain = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub" && o.id != equipped)
        .unwrap()
        .id;
    // Short Sword's +1/+1 and the Outfitter's +1/+1.
    assert_eq!(s.power(equipped), Some(4));
    assert_eq!(s.power(plain), Some(2));
    assert_eq!(s.power(bf(&s, P1, &BEAR_CUB)), Some(2));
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
    // A plain Bear dying draws nothing.
    let hand = s.player(P0).hand.len();
    let s = bolt(&s, plain);
    assert!(s.object(plain).is_none());
    assert_eq!(s.player(P0).hand.len(), hand);
    // The equipped 4/4 survives one Bolt, dies to a second: one card.
    let s = bolt(&s, equipped);
    assert_eq!(s.player(P0).hand.len(), hand);
    let s = bolt(&s, equipped);
    assert!(s.object(equipped).is_none());
    assert_eq!(s.player(P0).hand.len(), hand + 1);
}

// ----- Wall of Resurgence -----

#[test]
fn wall_of_resurgence_animates_a_land_with_three_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[WALL_OF_RESURGENCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast_pool(&s, &WALL_OF_RESURGENCE, vec![]));
    let s = targets_p0(&s, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let c = s.characteristics(forest).unwrap();
    assert!(c.types.contains(&CardType::Creature) && c.types.contains(&CardType::Land));
    assert!(c.has_subtype("Elemental"));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
}

#[test]
fn wall_of_resurgence_declined_leaves_the_land_alone() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .hand(P0, &[WALL_OF_RESURGENCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast_pool(&s, &WALL_OF_RESURGENCE, vec![]));
    let s = targets_p0(&s, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(
        !s.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

// ----- Rulings -----

/// Ruling: Iona's Blessing's extra block is cumulative: two let it block
/// three creatures.
#[test]
fn two_ionas_blessings_block_three_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .attached(P1, &IONAS_BLESSING, P1, &BEAR_CUB)
        .attached(P1, &IONAS_BLESSING, P1, &BEAR_CUB)
        .build();
    let mine: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    let blocker = bf(&s, P1, &BEAR_CUB);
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
    let blocks = GameAction::declare_blockers(
        P1,
        mine.iter()
            .map(|a| BlockDeclaration {
                blocker,
                attacker: *a,
            })
            .collect(),
    )
    .build();
    assert!(apply(&s, blocks, &ApplyFlags::NONE).is_ok());
}

/// Ruling: if Isolation Zone leaves the battlefield before its ability
/// resolves, nothing is exiled.
#[test]
fn isolation_zone_removed_in_response_exiles_nothing() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ISOLATION_ZONE, DISENCHANT])
        .mana(P0, ManaType::White, 6)
        .build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &ISOLATION_ZONE, vec![]));
    let s = targets_p0(&s, vec![obj(theirs)]);
    let zone = bf(&s, P0, &ISOLATION_ZONE);
    let d = s.find_in_hand(P0, &DISENCHANT).unwrap();
    let s = settle(&cast_from(&s, P0, d, vec![obj(zone)], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_some());
}

/// Ruling: targeting a land that's already a creature sets its base power
/// and toughness to 0/0 again; its counters still apply.
#[test]
fn wall_of_resurgence_on_a_land_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .counters(P0, &FOREST, CounterKind::PlusOnePlusOne, 2)
        .hand(P0, &[WALL_OF_RESURGENCE])
        .mana(P0, ManaType::White, 3)
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = resolve_top(&cast_pool(&s, &WALL_OF_RESURGENCE, vec![]));
    let s = targets_p0(&s, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(5), Some(5)));
}

/// Ruling: General Tazri's bonus is fixed when the ability resolves.
#[test]
fn general_tazri_bonus_doesnt_change_later() {
    let s = Scenario::new()
        .battlefield(P0, &[GENERAL_TAZRI])
        .permanent(P0, ally("Blue Ally", "{U}"))
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let t = bf(&s, P0, &GENERAL_TAZRI);
    let blue = s.find_on_battlefield_named(P0, "Blue Ally").unwrap();
    let i = ability_index(&s, t, "number of colors");
    let s = settle(&activate(&s, P0, t, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(t), Some(5));
    // Another Ally entering later is a bonus of +0 and doesn't change the rest.
    assert_eq!(s.power(blue), Some(3));
}

fn plus(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne) as i32
}

/// Expedition Raptor: entering, support 2: a +1/+1 counter on each of up to 2
/// other target creatures.
#[test]
fn expedition_raptor_supports_2() {
    let s = Scenario::new()
        .hand(P0, &[EXPEDITION_RAPTOR])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &EXPEDITION_RAPTOR,
        vec![],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let me = s.find_on_battlefield(P0, &EXPEDITION_RAPTOR).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!((plus(&s, bears), plus(&s, lions), plus(&s, me)), (1, 1, 0));
}

/// Relief Captain: entering, support 3: a +1/+1 counter on each of up to 3
/// other target creatures.
#[test]
fn relief_captain_supports_3() {
    let s = Scenario::new()
        .hand(P0, &[RELIEF_CAPTAIN])
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &RELIEF_CAPTAIN, vec![], Payment::from_pool()));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let me = s.find_on_battlefield(P0, &RELIEF_CAPTAIN).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(bears), Target::Object(lions)]);
    let s = resolve_top(&s);
    assert_eq!((plus(&s, bears), plus(&s, lions), plus(&s, me)), (1, 1, 0));
}

/// Shoulder to Shoulder: support 2 (any creatures), then draw a card.
#[test]
fn shoulder_to_shoulder_supports_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[SHOULDER_TO_SHOULDER])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 3)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOULDER_TO_SHOULDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(plus(&s, bears), 1);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Dazzling Reflection: gain life equal to the creature's power; its next
/// damage this turn is prevented, its combat damage included.
#[test]
fn dazzling_reflection_gains_life_and_prevents_the_next_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .hand(P0, &[DAZZLING_REFLECTION])
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let s = settle(&cast_pool(&s, &DAZZLING_REFLECTION, vec![obj(angel)]));
    assert_eq!(life(&s, P0), 24);
    let s = hit_unblocked(&s, angel);
    assert_eq!(life(&s, P1), 20, "the combat damage was prevented");
}
