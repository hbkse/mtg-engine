//! Behaviour tests for the red Battle for Zendikar (BFZ) cards.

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

/// Resolves the stack until it's empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn targets(s: &GameState, t: Vec<Target>) -> GameState {
    assert!(
        matches!(s.pending, Some(Decision::TriggerTargets { .. })),
        "expected a target prompt, got {:?}",
        s.pending
    );
    choose_targets(s, P0, t)
}

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

/// A turn-1 position with `card` in play and a land to play.
fn landfall_position(card: OracleId, land: OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, &[card])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[land])
        .build()
}

// ----- Landfall creatures -----

#[test]
fn landfall_pumps_and_keywords() {
    let s = landfall_position(VALAKUT_PREDATOR, MOUNTAIN);
    let p = bf(&s, P0, &VALAKUT_PREDATOR);
    let s = settle(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!((s.power(p), s.toughness(p)), (Some(4), Some(4)));

    let s = landfall_position(MAKINDI_SLIDERUNNER, MOUNTAIN);
    let p = bf(&s, P0, &MAKINDI_SLIDERUNNER);
    assert!(s.has_keyword(p, Keyword::Trample));
    let s = settle(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!((s.power(p), s.toughness(p)), (Some(3), Some(2)));

    let s = landfall_position(BELLIGERENT_WHIPTAIL, MOUNTAIN);
    let p = bf(&s, P0, &BELLIGERENT_WHIPTAIL);
    assert!(!s.has_keyword(p, Keyword::FirstStrike));
    let s = settle(&play_land(&s, P0, &MOUNTAIN));
    assert!(s.has_keyword(p, Keyword::FirstStrike));
}

#[test]
fn tunneling_geopede_damages_each_opponent_on_landfall() {
    let s = landfall_position(TUNNELING_GEOPEDE, MOUNTAIN);
    let s = settle(&play_land(&s, P0, &MOUNTAIN));
    assert_eq!(life(&s, P1), 19);
    assert_eq!(life(&s, P0), 20);
}

#[test]
fn akoum_hellkite_deals_two_for_a_mountain_and_one_otherwise() {
    let s = landfall_position(AKOUM_HELLKITE, MOUNTAIN);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 18);
    let s = landfall_position(AKOUM_HELLKITE, FOREST);
    let s = play_land(&s, P0, &FOREST);
    let s = settle(&targets(&s, vec![Target::Player(P1)]));
    assert_eq!(life(&s, P1), 19);
    // It can hit a creature too.
    let s = landfall_position(AKOUM_HELLKITE, MOUNTAIN);
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = settle(&targets(&s, vec![obj(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

#[test]
fn akoum_stonewaker_pays_for_a_temporary_elemental() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[AKOUM_STONEWAKER])
            .hand(P0, &[MOUNTAIN])
            .mana(P0, ManaType::Red, 3)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build()
    };
    let s = play_land(&build(), P0, &MOUNTAIN);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    let tokens: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 1);
    let t = tokens[0];
    assert_eq!((s.power(t), s.toughness(t)), (Some(3), Some(1)));
    assert!(s.has_keyword(t, Keyword::Trample) && s.has_keyword(t, Keyword::Haste));
    // Exiled at the beginning of the next end step.
    let s = settle(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    assert!(s.object(t).is_none());
    // Declined: no token.
    let s = play_land(&build(), P0, &MOUNTAIN);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(
        s.permanents()
            .all(|o| !(o.controller == P0 && o.card.is_token))
    );
}

// ----- Akoum Firebird -----

#[test]
fn akoum_firebird_attacks_each_combat() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AKOUM_FIREBIRD])
        .build();
    let b = bf(&s, P0, &AKOUM_FIREBIRD);
    assert!(s.has_keyword(b, Keyword::Flying) && s.has_keyword(b, Keyword::Haste));
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(
                P0,
                vec![AttackDeclaration {
                    attacker: b,
                    target: AttackTarget::Player(P1),
                }]
            )
            .build(),
            &ApplyFlags::NONE
        )
        .is_ok()
    );
}

#[test]
fn akoum_firebird_returns_from_the_graveyard_on_landfall_for_six() {
    let build = || {
        Scenario::new()
            .graveyard(P0, &[AKOUM_FIREBIRD])
            .hand(P0, &[MOUNTAIN])
            .mana(P0, ManaType::Red, 6)
            .build()
    };
    let s = play_land(&build(), P0, &MOUNTAIN);
    let s = resolve_top(&s);
    let s = pay(&s, P0, Some(Payment::from_pool()));
    assert!(s.find_on_battlefield(P0, &AKOUM_FIREBIRD).is_some());
    let s = play_land(&build(), P0, &MOUNTAIN);
    let s = resolve_top(&s);
    let s = pay(&s, P0, None);
    assert!(s.find_in_graveyard(P0, &AKOUM_FIREBIRD).is_some());
}

// ----- Rally -----

fn rally_check(rally: OracleId, keyword: Keyword) {
    let s = Scenario::new()
        .battlefield(P0, &[rally.clone(), BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[EXPEDITION_ENVOY])
        .mana(P0, ManaType::White, 1)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
    assert!(s.has_keyword(cub, keyword));
    assert!(s.has_keyword(bf(&s, P0, &rally), keyword));
    assert!(!s.has_keyword(theirs, keyword));
}

#[test]
fn chasm_guide_gives_haste() {
    rally_check(CHASM_GUIDE, Keyword::Haste);
}

#[test]
fn firemantle_mage_gives_menace() {
    rally_check(FIREMANTLE_MAGE, Keyword::Menace);
}

#[test]
fn ondu_champion_gives_trample() {
    rally_check(ONDU_CHAMPION, Keyword::Trample);
}

// ----- Lavastep Raider, Valakut Invoker, Shatterskull Recruit -----

#[test]
fn lavastep_raider_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[LAVASTEP_RAIDER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let r = bf(&s, P0, &LAVASTEP_RAIDER);
    let i = ability_index(&s, r, "+2/+0");
    let s = settle(&activate(&s, P0, r, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!((s.power(r), s.toughness(r)), (Some(3), Some(2)));
}

#[test]
fn valakut_invoker_deals_three_for_eight() {
    let s = Scenario::new()
        .battlefield(P0, &[VALAKUT_INVOKER])
        .mana(P0, ManaType::Red, 8)
        .build();
    let v = bf(&s, P0, &VALAKUT_INVOKER);
    let i = ability_index(&s, v, "3 damage");
    let s =
        settle(&activate(&s, P0, v, i, vec![Target::Player(P1)], Payment::from_pool()).unwrap());
    assert_eq!(life(&s, P1), 17);
}

#[test]
fn shatterskull_recruit_has_menace() {
    let s = Scenario::new()
        .battlefield(P0, &[SHATTERSKULL_RECRUIT])
        .build();
    assert!(s.has_keyword(bf(&s, P0, &SHATTERSKULL_RECRUIT), Keyword::Menace));
}

// ----- Outnumber, Stonefury, Radiant Flames, Rolling Thunder, Volcanic Upheaval -----

#[test]
fn outnumber_deals_damage_equal_to_your_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, BEAR_CUB])
        .battlefield(P1, &[GUARDIAN_OF_TAZEEM])
        .hand(P0, &[OUTNUMBER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let g = bf(&s, P1, &GUARDIAN_OF_TAZEEM);
    let s = settle(&cast_pool(&s, &OUTNUMBER, vec![obj(g)]));
    assert_eq!(s.object(g).unwrap().damage, 2);
}

#[test]
fn stonefury_deals_damage_equal_to_your_lands() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GUARDIAN_OF_TAZEEM, MOUNTAIN])
        .hand(P0, &[STONEFURY])
        .mana(P0, ManaType::Red, 5)
        .build();
    let g = bf(&s, P1, &GUARDIAN_OF_TAZEEM);
    let s = settle(&cast_pool(&s, &STONEFURY, vec![obj(g)]));
    assert_eq!(s.object(g).unwrap().damage, 3, "only your lands count");
}

#[test]
fn radiant_flames_deals_damage_per_color_to_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GUARDIAN_OF_TAZEEM])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[RADIANT_FLAMES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let g = bf(&s, P0, &GUARDIAN_OF_TAZEEM);
    let s = settle(&cast_pool(&s, &RADIANT_FLAMES, vec![]));
    assert!(
        s.find_in_graveyard(P1, &BEAR_CUB).is_some(),
        "3 damage kills a Bear"
    );
    assert_eq!(s.object(g).unwrap().damage, 3, "your own creatures too");
}

#[test]
fn rolling_thunder_divides_x_damage() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROLLING_THUNDER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_x(
        &s,
        P0,
        &ROLLING_THUNDER,
        vec![obj(cub), obj(cub), Target::Player(P1)],
        3,
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(life(&s, P1), 19);
}

#[test]
fn volcanic_upheaval_destroys_a_land() {
    let s = Scenario::new()
        .battlefield(P1, &[FOREST])
        .hand(P0, &[VOLCANIC_UPHEAVAL])
        .mana(P0, ManaType::Red, 4)
        .build();
    let f = bf(&s, P1, &FOREST);
    let s = settle(&cast_pool(&s, &VOLCANIC_UPHEAVAL, vec![obj(f)]));
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

// ----- Reckless Cohort -----

#[test]
fn reckless_cohort_must_attack_unless_you_control_another_ally() {
    let attack_empty = |s: &GameState| {
        apply(
            s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE,
        )
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RECKLESS_COHORT])
        .build();
    assert!(attack_empty(&s).is_err());
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[RECKLESS_COHORT, EXPEDITION_ENVOY])
        .build();
    assert!(attack_empty(&s).is_ok());
}

// ----- Retreat to Valakut -----

#[test]
fn retreat_to_valakut_modes() {
    let build = || {
        Scenario::new()
            .battlefield(P0, &[RETREAT_TO_VALAKUT, BEAR_CUB])
            .battlefield(P1, &[BEAR_CUB])
            .hand(P0, &[MOUNTAIN])
            .build()
    };
    let s = build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = option(&s, P0, 0);
    let s = settle(&targets(&s, vec![obj(cub)]));
    assert_eq!(s.power(cub), Some(4));
    // Can't block this turn.
    let s = build();
    let theirs = bf(&s, P1, &BEAR_CUB);
    let mine = bf(&s, P0, &BEAR_CUB);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = option(&s, P0, 1);
    let s = settle(&targets(&s, vec![obj(theirs)]));
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = advance_until(&attack(&s, P0, &[mine], P1), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let refused = apply(
        &s,
        GameAction::declare_blockers(
            P1,
            vec![BlockDeclaration {
                blocker: theirs,
                attacker: mine,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

/// Vile Aggregate: its power is the number of colorless creatures you
/// control (itself included: devoid).
#[test]
fn vile_aggregate_counts_colorless_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[VILE_AGGREGATE, CULLING_DRONE, GRIZZLY_BEARS])
        .battlefield(P1, &[CULLING_DRONE])
        .build();
    let id = s.find_on_battlefield(P0, &VILE_AGGREGATE).unwrap();
    assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(5)));
    assert!(s.has_keyword(id, Keyword::Trample));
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

/// Boiling Earth: 1 damage to each creature your opponents control.
#[test]
fn boiling_earth_pings_their_creatures() {
    let s = Scenario::new()
        .hand(P0, &[BOILING_EARTH])
        .battlefield(P0, &[MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 7)
        .build();
    let land = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let mine = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = cast_awakened(&s, &BOILING_EARTH, vec![Target::Object(land)]);
    assert_eq!(s.object(theirs).unwrap().damage, 1);
    assert_eq!(s.object(mine).unwrap().damage, 0);
    assert_awakened(&s, land, 4);
}

/// Processor Assault: its additional cost puts a card an opponent owns
/// from exile into that player's graveyard; without one it can't be cast.
#[test]
fn processor_assault_needs_a_processed_card() {
    let s = Scenario::new()
        .hand(P0, &[PROCESSOR_ASSAULT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P0, &[FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let mine = exiled_owned_by(&s, P0)[0];
    let pay = |id| Payment {
        additional: vec![AdditionalCost::PutIntoGraveyard(id)],
        ..Payment::from_pool()
    };
    assert!(
        try_cast(
            &s,
            P0,
            &PROCESSOR_ASSAULT,
            vec![Target::Object(bears)],
            pay(mine)
        )
        .is_err()
    );
    let s = Scenario::new()
        .hand(P0, &[PROCESSOR_ASSAULT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .exile(P1, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let theirs = exiled_owned_by(&s, P1)[0];
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROCESSOR_ASSAULT,
        vec![Target::Object(bears)],
        pay(theirs),
    ));
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
}

/// Zada, Hedron Grinder: a spell targeting only Zada is copied for each
/// other creature you control it could target (not an opponent's, not a
/// player), each copy targeting one of them.
#[test]
fn zada_copies_for_each_other_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[ZADA_HEDRON_GRINDER, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[GIANT_GROWTH])
        .mana(P0, ManaType::Green, 1)
        .build();
    let zada = s.find_on_battlefield(P0, &ZADA_HEDRON_GRINDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let cub = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(zada)],
        Payment::from_pool(),
    );
    let mut s = resolve_top(&s);
    assert_eq!(s.stack.len(), 3, "the Growth and two copies");
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    let power = |id| s.characteristics(id).unwrap().power.unwrap();
    assert_eq!(
        (power(zada), power(bears), power(lions), power(cub)),
        (6, 5, 5, 2)
    );
}

/// Rolling Thunder: "X damage divided as you choose among any number of
/// targets". Rules 107.1c / 115.6 / 601.2d: "any number" includes zero, whatever the total (Fireball's ruling): with X 3 it may be cast with no
/// targets, and deals nothing.
#[test]
fn rolling_thunder_may_have_no_targets() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[ROLLING_THUNDER])
        .mana(P0, ManaType::Red, 5)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_x(
        &s,
        P0,
        &ROLLING_THUNDER,
        vec![],
        3,
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P0, &ROLLING_THUNDER).is_some(),
        "it resolved"
    );
    assert_eq!(s.object(cub).unwrap().damage, 0);
    assert_eq!(life(&s, P1), 20);
}
