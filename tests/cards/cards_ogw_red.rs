//! Behaviour tests for the red Oath of the Gatewatch (OGW) cards.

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

fn cast_pool(s: &GameState, card: &OracleId, t: Vec<Target>) -> GameState {
    cast(s, P0, card, t, Payment::from_pool())
}

fn tap_ally(ally: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(vec![ally])],
        ..Payment::default()
    }
}

fn tokens_named(s: &GameState, p: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

// ----- Akoum Flameseeker, Zada's Commando -----

fn ally(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("ogw-r-{name}")),
        name,
        "{W}",
        &["Human", "Ally"],
        1,
        1,
    )
}

#[test]
fn akoum_flameseeker_loots_only_if_it_discards() {
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_FLAMESEEKER])
        .permanent(P0, ally("Partner"))
        .hand(P0, &[FOREST])
        .unknown_library(P0, 5)
        .build();
    let a = bf(&s, P0, &AKOUM_FLAMESEEKER);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let i = ability_index(&s, a, "Discard a card");
    let s = activate(&s, P0, a, i, vec![], tap_ally(p)).unwrap();
    let s = settle(&s);
    // One card in hand: it's discarded at once, then one is drawn.
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    // Empty hand: nothing to discard, so nothing drawn.
    let s = Scenario::new()
        .battlefield(P0, &[AKOUM_FLAMESEEKER])
        .permanent(P0, ally("Partner"))
        .unknown_library(P0, 5)
        .build();
    let a = bf(&s, P0, &AKOUM_FLAMESEEKER);
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let i = ability_index(&s, a, "Discard a card");
    let s = settle(&activate(&s, P0, a, i, vec![], tap_ally(p)).unwrap());
    assert!(s.player(P0).hand.is_empty());
}

#[test]
fn zadas_commando_pings_an_opponent_or_planeswalker() {
    let s = Scenario::new()
        .battlefield(P0, &[ZADAS_COMMANDO])
        .permanent(P0, ally("Partner"))
        .battlefield(P1, &[BEAR_CUB, GIDEON_ALLY_OF_ZENDIKAR])
        .build();
    let z = bf(&s, P0, &ZADAS_COMMANDO);
    assert!(s.has_keyword(z, Keyword::FirstStrike));
    let p = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let cub = bf(&s, P1, &BEAR_CUB);
    let gideon = bf(&s, P1, &GIDEON_ALLY_OF_ZENDIKAR);
    let i = ability_index(&s, z, "1 damage");
    // A creature isn't a legal target.
    assert!(activate(&s, P0, z, i, vec![obj(cub)], tap_ally(p)).is_err());
    let t = settle(&activate(&s, P0, z, i, vec![Target::Player(P1)], tap_ally(p)).unwrap());
    assert_eq!(life(&t, P1), 19);
    let t = settle(&activate(&s, P0, z, i, vec![obj(gideon)], tap_ally(p)).unwrap());
    assert_eq!(t.object(gideon).unwrap().counter(&CounterKind::Loyalty), 3);
}

// ----- Chandra, Flamecaller -----

#[test]
fn chandra_plus_one_makes_two_hasty_elementals_exiled_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMECALLER])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let c = bf(&s, P0, &CHANDRA_FLAMECALLER);
    let i = ability_index(&s, c, "Elemental");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    let e = tokens_named(&s, P0, "Elemental Token");
    assert_eq!(e.len(), 2);
    for t in &e {
        assert_eq!((s.power(*t), s.toughness(*t)), (Some(3), Some(1)));
        assert!(s.has_keyword(*t, Keyword::Haste));
    }
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert!(tokens_named(&s, P0, "Elemental Token").is_empty());
}

#[test]
fn chandra_zero_wheels_your_hand_plus_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMECALLER])
        .hand(P0, &[FOREST, FOREST, FOREST])
        .unknown_library(P0, 10)
        .build();
    let c = bf(&s, P0, &CHANDRA_FLAMECALLER);
    let i = ability_index(&s, c, "plus one");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 4);
    assert_eq!(s.player(P0).graveyard.len(), 3);
}

#[test]
fn chandra_minus_x_damages_every_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMECALLER, BEAR_CUB, GUARDIAN_OF_TAZEEM])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let c = bf(&s, P0, &CHANDRA_FLAMECALLER);
    let i = ability_index(&s, c, "damage to each creature");
    let s = settle(&activate_x(&s, P0, c, i, vec![], Payment::from_pool(), 2).unwrap());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s.object(bf(&s, P0, &GUARDIAN_OF_TAZEEM)).unwrap().damage, 2);
    assert_eq!(s.object(c).unwrap().counter(&CounterKind::Loyalty), 2);
}

// ----- Cinder Hellion -----

#[test]
fn cinder_hellion_hits_an_opponent_or_planeswalker() {
    let s = Scenario::new()
        .hand(P0, &[CINDER_HELLION])
        .mana(P0, ManaType::Red, 5)
        .build();
    let s = resolve_top(&cast_pool(&s, &CINDER_HELLION, vec![]));
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
    let hellion = bf(&s, P0, &CINDER_HELLION);
    assert!(s.has_keyword(hellion, Keyword::Trample));
}

// ----- Devour in Flames -----

#[test]
fn devour_in_flames_returns_a_land_and_deals_five() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN])
        .battlefield(P1, &[GUARDIAN_OF_TAZEEM])
        .hand(P0, &[DEVOUR_IN_FLAMES])
        .mana(P0, ManaType::Red, 3)
        .build();
    let g = bf(&s, P1, &GUARDIAN_OF_TAZEEM);
    let m = bf(&s, P0, &MOUNTAIN);
    let s = settle(&cast(
        &s,
        P0,
        &DEVOUR_IN_FLAMES,
        vec![obj(g)],
        Payment {
            additional: vec![AdditionalCost::Return(m)],
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_in_graveyard(P1, &GUARDIAN_OF_TAZEEM).is_some());
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
}

// ----- Embodiment of Fury -----

#[test]
fn embodiment_of_fury_animates_a_land_and_gives_land_creatures_trample() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBODIMENT_OF_FURY, FOREST])
        .hand(P0, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(3), Some(3)));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert!(s.has_keyword(forest, Keyword::Trample));
    // Declined: it stays a land.
    let s = Scenario::new()
        .battlefield(P0, &[EMBODIMENT_OF_FURY, FOREST])
        .hand(P0, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(
        !s.characteristics(forest)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

// ----- Expedite -----

#[test]
fn expedite_gives_haste_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[EXPEDITE])
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 5)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXPEDITE, vec![obj(cub)]));
    assert!(s.has_keyword(cub, Keyword::Haste));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Goblin Dark-Dwellers -----

#[test]
fn goblin_dark_dwellers_recasts_a_cheap_spell_and_exiles_it() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT, DEVOUR_IN_FLAMES])
        .hand(P0, &[GOBLIN_DARK_DWELLERS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let devour = s.find_in_graveyard(P0, &DEVOUR_IN_FLAMES).unwrap();
    let s = resolve_top(&cast_pool(&s, &GOBLIN_DARK_DWELLERS, vec![]));
    // Mana value 3 is fine, but Devour is a sorcery with an additional
    // cost; the Bolt is the clean target.
    let _ = devour;
    let s = choose_targets(&s, P0, vec![obj(bolt)]);
    let s = resolve_top(&s);
    let s = cast_from(
        &s,
        P0,
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::CastIfAble { card, .. },
                ..
            }) => *card,
            other => panic!("expected a cast offer, got {other:?}"),
        },
        vec![Target::Player(P1)],
        free(),
    )
    .unwrap();
    let s = settle(&s);
    assert_eq!(life(&s, P1), 17);
    assert!(
        s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_none(),
        "exiled instead"
    );
}

// ----- Kazuul's Toll Collector -----

#[test]
fn kazuuls_toll_collector_attaches_equipment_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[KAZUULS_TOLL_COLLECTOR, SHORT_SWORD])
        .build();
    let k = bf(&s, P0, &KAZUULS_TOLL_COLLECTOR);
    let sword = bf(&s, P0, &SHORT_SWORD);
    let i = ability_index(&s, k, "Attach target Equipment");
    let s = settle(&activate(&s, P0, k, i, vec![obj(sword)], Payment::from_pool()).unwrap());
    assert_eq!(s.object(sword).unwrap().attached_to, Some(k));
    assert_eq!(s.power(k), Some(4));
}

// ----- Oath of Chandra -----

#[test]
fn oath_of_chandra_hits_a_creature_and_burns_after_a_planeswalker_enters() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[OATH_OF_CHANDRA, GIDEON_ALLY_OF_ZENDIKAR])
        .mana(P0, ManaType::Red, 2)
        .mana(P0, ManaType::White, 4)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(&s, &OATH_OF_CHANDRA, vec![]));
    let s = choose_targets(&s, P0, vec![obj(cub)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    // A planeswalker enters: 2 damage at the end step.
    let s = settle(&cast_pool(&s, &GIDEON_ALLY_OF_ZENDIKAR, vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
}

#[test]
fn oath_of_chandra_without_a_planeswalker_does_nothing_at_end_step() {
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_CHANDRA])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty());
    assert_eq!(life(&s, P1), 20);
}

// ----- Pyromancer's Assault -----

#[test]
fn pyromancers_assault_triggers_on_the_second_spell_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_ASSAULT])
        .hand(P0, &[EXPEDITE, EXPEDITE])
        .battlefield(P1, &[BEAR_CUB])
        .mana(P0, ManaType::Red, 2)
        .unknown_library(P0, 5)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXPEDITE, vec![obj(cub)]));
    assert!(s.pending.is_none() && s.stack.is_empty());
    let s = cast_pool(&s, &EXPEDITE, vec![obj(cub)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
}

// ----- Sparkmage's Gambit -----

#[test]
fn sparkmages_gambit_pings_up_to_two_and_stops_them_blocking() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB, BEAR_CUB])
        .hand(P0, &[SPARKMAGES_GAMBIT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let mine = bf(&s, P0, &BEAR_CUB);
    let theirs: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P1)
        .map(|o| o.id)
        .collect();
    let s = settle(&cast_pool(
        &s,
        &SPARKMAGES_GAMBIT,
        vec![obj(theirs[0]), obj(theirs[1])],
    ));
    assert_eq!(s.object(theirs[0]).unwrap().damage, 1);
    assert_eq!(s.object(theirs[1]).unwrap().damage, 1);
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
                blocker: theirs[0],
                attacker: mine,
            }],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(refused.is_err());
}

// ----- Tears of Valakut -----

#[test]
fn tears_of_valakut_hits_only_fliers() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUD_MANTA, BEAR_CUB])
        .hand(P0, &[TEARS_OF_VALAKUT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let manta = bf(&s, P1, &CLOUD_MANTA);
    let cub = bf(&s, P1, &BEAR_CUB);
    assert!(
        try_cast(
            &s,
            P0,
            &TEARS_OF_VALAKUT,
            vec![obj(cub)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = settle(&cast_pool(&s, &TEARS_OF_VALAKUT, vec![obj(manta)]));
    assert!(s.find_in_graveyard(P1, &CLOUD_MANTA).is_some());
}

#[test]
fn tears_of_valakut_cant_be_countered() {
    let s = Scenario::new()
        .battlefield(P1, &[CLOUD_MANTA])
        .hand(P0, &[TEARS_OF_VALAKUT])
        .hand(P1, &[BROKEN_CONCENTRATION])
        .mana(P0, ManaType::Red, 2)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let manta = bf(&s, P1, &CLOUD_MANTA);
    let s = cast_pool(&s, &TEARS_OF_VALAKUT, vec![obj(manta)]);
    let spell = spell_at(&s, 0);
    let mut s = s;
    s.priority = Some(P1);
    let s = settle(&cast(
        &s,
        P1,
        &BROKEN_CONCENTRATION,
        vec![obj(spell)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &CLOUD_MANTA).is_some(),
        "it resolved anyway"
    );
}

// ----- Rulings -----

/// Ruling: with an empty hand, Chandra's second ability draws one card.
#[test]
fn chandra_zero_with_an_empty_hand_draws_one() {
    let s = Scenario::new()
        .battlefield(P0, &[CHANDRA_FLAMECALLER])
        .unknown_library(P0, 10)
        .build();
    let c = bf(&s, P0, &CHANDRA_FLAMECALLER);
    let i = ability_index(&s, c, "plus one");
    let s = settle(&activate(&s, P0, c, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Ruling: a land that's already a creature gets base 3/3 again and keeps
/// its counters (three counters make it 6/6).
#[test]
fn embodiment_of_fury_on_a_land_with_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[EMBODIMENT_OF_FURY, FOREST])
        .counters(P0, &FOREST, CounterKind::PlusOnePlusOne, 3)
        .hand(P0, &[MOUNTAIN])
        .build();
    let forest = bf(&s, P0, &FOREST);
    let s = play_land(&s, P0, &MOUNTAIN);
    let s = choose_targets(&s, P0, vec![obj(forest)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(6), Some(6)));
}

/// Ruling: if you can't or choose not to cast the card, it stays in the
/// graveyard.
#[test]
fn goblin_dark_dwellers_declined_leaves_the_card_in_the_graveyard() {
    let s = Scenario::new()
        .graveyard(P0, &[LIGHTNING_BOLT])
        .hand(P0, &[GOBLIN_DARK_DWELLERS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let s = resolve_top(&cast_pool(&s, &GOBLIN_DARK_DWELLERS, vec![]));
    let s = choose_targets(&s, P0, vec![obj(bolt)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 0);
    assert!(s.find_in_graveyard(P0, &LIGHTNING_BOLT).is_some());
    assert_eq!(life(&s, P1), 20);
}

/// Ruling: Oath of Chandra's end-step ability triggers only once per turn,
/// even if more than one planeswalker entered.
#[test]
fn oath_of_chandra_triggers_once_for_two_planeswalkers() {
    let s = Scenario::new()
        .battlefield(P0, &[OATH_OF_CHANDRA])
        .hand(P0, &[GIDEON_ALLY_OF_ZENDIKAR, NISSA_VOICE_OF_ZENDIKAR])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Green, 3)
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let s = settle(&cast_pool(&s, &GIDEON_ALLY_OF_ZENDIKAR, vec![]));
    let s = settle(&cast_pool(&s, &NISSA_VOICE_OF_ZENDIKAR, vec![]));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = settle(&s);
    assert_eq!(life(&s, P1), 18);
}

/// Ruling: it triggers on the second spell only, not the third.
#[test]
fn pyromancers_assault_doesnt_trigger_on_the_third_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[PYROMANCERS_ASSAULT, BEAR_CUB])
        .hand(P0, &[EXPEDITE, EXPEDITE, EXPEDITE])
        .mana(P0, ManaType::Red, 3)
        .unknown_library(P0, 10)
        .build();
    let cub = bf(&s, P0, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &EXPEDITE, vec![obj(cub)]));
    let s = cast_pool(&s, &EXPEDITE, vec![obj(cub)]);
    let s = choose_targets(&s, P0, vec![Target::Player(P1)]);
    let s = settle(&s);
    let s = settle(&cast_pool(&s, &EXPEDITE, vec![obj(cub)]));
    assert!(s.pending.is_none());
    assert_eq!(life(&s, P1), 18);
}

/// The payment for a spell cast for its surge cost (its printed
/// alternative cost, rule 702.117a), from the mana pool.
fn surge_cost() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        ..Payment::from_pool()
    }
}

/// P0 casts Lightning Bolt at P1 and it resolves: a spell cast this turn.
fn after_a_bolt(s: &GameState) -> GameState {
    resolve_top(&cast(
        s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ))
}

/// Boulder Salvo: surged for {1}{R}, 4 damage to target creature.
#[test]
fn boulder_salvo_surges() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, BOULDER_SALVO])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOULDER_SALVO,
        vec![Target::Object(angel)],
        surge_cost(),
    ));
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
}

/// Fall of the Titans: surged for {X}{R} (X=3 for {3}{R}), X damage to
/// each of up to two targets.
#[test]
fn fall_of_the_titans_surges_with_x() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, FALL_OF_THE_TITANS])
        .mana(P0, ManaType::Red, 5)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let s = after_a_bolt(&s);
    let card = s.find_in_hand(P0, &FALL_OF_THE_TITANS).unwrap();
    let s = resolve_top(&act(
        &s,
        GameAction::cast(P0, card)
            .targets(vec![Target::Object(bears), Target::Player(P1)])
            .payment(surge_cost())
            .x(3)
            .build(),
    ));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.player(P1).life, 14);
}

/// Goblin Freerunner: surged for {1}{R}; menace.
#[test]
fn goblin_freerunner_surges() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, GOBLIN_FREERUNNER])
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(&s, P0, &GOBLIN_FREERUNNER, vec![], surge_cost()));
    let id = s.find_on_battlefield(P0, &GOBLIN_FREERUNNER).unwrap();
    assert!(s.has_keyword(id, Keyword::Menace));
}

/// Reckless Bushwhacker: surged, the other creatures get +1/+0 and haste;
/// cast normally, no trigger.
#[test]
fn reckless_bushwhacker_rallies_when_surged() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, RECKLESS_BUSHWHACKER])
        .mana(P0, ManaType::Red, 3)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let normal = Scenario::new().mana(P0, ManaType::Red, 1).add_to(&s);
    let normal = resolve_top(&cast(
        &normal,
        P0,
        &RECKLESS_BUSHWHACKER,
        vec![],
        Payment::from_pool(),
    ));
    assert!(normal.stack.is_empty(), "no surge, no trigger");
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(&s, P0, &RECKLESS_BUSHWHACKER, vec![], surge_cost()));
    let s = resolve_top(&s);
    assert_eq!(s.power(bears), Some(3));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Tyrant of Valakut: surged, it deals 3 damage to any target.
#[test]
fn tyrant_of_valakut_burns_when_surged() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT, TYRANT_OF_VALAKUT])
        .mana(P0, ManaType::Red, 6)
        .build();
    let s = after_a_bolt(&s);
    let s = resolve_top(&cast(&s, P0, &TYRANT_OF_VALAKUT, vec![], surge_cost()));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 14);
}

/// Press into Service: support 2 on the first two targets only; the third
/// target is stolen, untapped and hasty, and gets no counter.
#[test]
fn press_into_service_supports_only_its_support_targets() {
    let mut s = Scenario::new()
        .hand(P0, &[PRESS_INTO_SERVICE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
    s.object_mut(lions).unwrap().tapped = true;
    let s = resolve_top(&cast(
        &s,
        P0,
        &PRESS_INTO_SERVICE,
        vec![
            Target::Object(bears),
            Target::Unchosen,
            Target::Object(lions),
        ],
        Payment::from_pool(),
    ));
    let plus = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!((plus(bears), plus(lions)), (1, 0));
    let o = s.object(lions).unwrap();
    assert_eq!(o.controller, P0);
    assert!(!o.tapped);
    assert!(s.has_keyword(lions, Keyword::Haste));
}
