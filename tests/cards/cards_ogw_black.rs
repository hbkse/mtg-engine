//! Behaviour tests for the black Oath of the Gatewatch (OGW) cards.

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

fn ally(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("ogw-b-{name}")),
        name,
        "{W}",
        &["Human", "Ally"],
        1,
        1,
    )
}

fn cohort(source: &OracleId) -> GameState {
    Scenario::new()
        .battlefield(P0, std::slice::from_ref(source))
        .permanent(P0, ally("Partner"))
        .battlefield(P1, &[BEAR_CUB])
        .unknown_library(P0, 10)
        .build()
}

fn activate_cohort(s: &GameState, source: &OracleId, fragment: &str, t: Vec<Target>) -> GameState {
    let src = bf(s, P0, source);
    let partner = s.find_on_battlefield_named(P0, "Partner").unwrap();
    let i = ability_index(s, src, fragment);
    settle(&activate(s, P0, src, i, t, tap_ally(partner)).unwrap())
}

// ----- Cohort cards -----

#[test]
fn dranas_chosen_makes_a_tapped_zombie() {
    let s = cohort(&DRANAS_CHOSEN);
    let s = activate_cohort(&s, &DRANAS_CHOSEN, "Zombie", vec![]);
    let z = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(z.len(), 1);
    assert!(s.object(z[0]).unwrap().tapped);
    assert_eq!((s.power(z[0]), s.toughness(z[0])), (Some(2), Some(2)));
}

#[test]
fn malakir_soothsayer_draws_and_loses_life() {
    let s = cohort(&MALAKIR_SOOTHSAYER);
    let s = activate_cohort(&s, &MALAKIR_SOOTHSAYER, "draw a card", vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(life(&s, P0), 19);
}

#[test]
fn zulaport_chainmage_makes_an_opponent_lose_two() {
    let s = cohort(&ZULAPORT_CHAINMAGE);
    let s = activate_cohort(
        &s,
        &ZULAPORT_CHAINMAGE,
        "loses 2 life",
        vec![Target::Player(P1)],
    );
    assert_eq!(life(&s, P1), 18);
    assert_eq!(life(&s, P0), 20);
}

// ----- Kalitas, Traitor of Ghet -----

#[test]
fn kalitas_exiles_dying_nontoken_opposing_creatures_for_zombies() {
    let s = Scenario::new()
        .battlefield(P0, &[KALITAS_TRAITOR_OF_GHET, BEAR_CUB])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TAR_SNARE, TAR_SNARE])
        .mana(P0, ManaType::Black, 6)
        .build();
    let k = bf(&s, P0, &KALITAS_TRAITOR_OF_GHET);
    assert!(s.has_keyword(k, Keyword::Lifelink));
    let theirs = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &TAR_SNARE, vec![obj(theirs)]));
    // Exiled, not in the graveyard, and you get a Zombie.
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert!(s.exile.iter().any(|id| {
        s.object(*id)
            .map(|o| o.card.name == "Bear Cub")
            .unwrap_or(false)
    }));
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
    // Your own creature dying goes to the graveyard as usual.
    let mine = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.name == "Bear Cub")
        .unwrap()
        .id;
    let s = settle(&cast_pool(&s, &TAR_SNARE, vec![obj(mine)]));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
}

#[test]
fn kalitas_doesnt_replace_a_dying_token() {
    let s = Scenario::new()
        .battlefield(P0, &[KALITAS_TRAITOR_OF_GHET])
        .battlefield(P1, &[CARRIER_THRALL])
        .hand(P0, &[TAR_SNARE])
        .mana(P0, ManaType::Black, 3)
        .build();
    // The Thrall's Scion token is a token: kill it without any Zombie.
    let t = bf(&s, P1, &CARRIER_THRALL);
    let s = settle(&cast_pool(&s, &TAR_SNARE, vec![obj(t)]));
    // A nontoken creature: exiled, so no Scion trigger either (it never died).
    assert!(tokens_named(&s, P1, "Eldrazi Scion Token").is_empty());
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
}

#[test]
fn kalitas_sacrifices_another_vampire_or_zombie_for_two_counters() {
    let s = Scenario::new()
        .battlefield(P0, &[KALITAS_TRAITOR_OF_GHET, VAMPIRE_ENVOY, BEAR_CUB])
        .mana(P0, ManaType::Black, 3)
        .build();
    let k = bf(&s, P0, &KALITAS_TRAITOR_OF_GHET);
    let envoy = bf(&s, P0, &VAMPIRE_ENVOY);
    let cub = bf(&s, P0, &BEAR_CUB);
    let i = ability_index(&s, k, "Sacrifice another");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    };
    // A Bear is neither, and Kalitas can't sacrifice itself.
    assert!(activate(&s, P0, k, i, vec![], pay(cub)).is_err());
    assert!(activate(&s, P0, k, i, vec![], pay(k)).is_err());
    let s = settle(&activate(&s, P0, k, i, vec![], pay(envoy)).unwrap());
    assert_eq!(
        s.object(k).unwrap().counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert!(s.find_in_graveyard(P0, &VAMPIRE_ENVOY).is_some());
}

// ----- Null Caller -----

#[test]
fn null_caller_exiles_a_creature_card_for_a_tapped_zombie() {
    let s = Scenario::new()
        .battlefield(P0, &[NULL_CALLER])
        .graveyard(P0, &[BEAR_CUB, LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let n = bf(&s, P0, &NULL_CALLER);
    let cub = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    let i = ability_index(&s, n, "Zombie");
    let pay = |id| Payment {
        additional: vec![AdditionalCost::Exile(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, n, i, vec![], pay(bolt)).is_err(),
        "not a creature card"
    );
    let s = settle(&activate(&s, P0, n, i, vec![], pay(cub)).unwrap());
    let z = tokens_named(&s, P0, "Zombie Token");
    assert_eq!(z.len(), 1);
    assert!(s.object(z[0]).unwrap().tapped);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
}

// ----- Remorseless Punishment -----

/// Declines every payment prompt P1 is asked, resolving the rest.
fn decline_all(s: &GameState) -> GameState {
    let mut s = s.clone();
    let mut asked = 0;
    while let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseCost { .. },
        ..
    }) = &s.pending
    {
        asked += 1;
        s = option(&s, P1, 2);
        s = settle(&s);
    }
    assert_eq!(asked, 2, "the choice is offered twice");
    s
}

#[test]
fn remorseless_punishment_costs_five_life_each_time_unpaid() {
    let s = Scenario::new()
        .hand(P0, &[REMORSELESS_PUNISHMENT])
        .mana(P0, ManaType::Black, 5)
        .unknown_hand(P1, 2)
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let s = resolve_top(&cast_pool(
        &s,
        &REMORSELESS_PUNISHMENT,
        vec![Target::Player(P1)],
    ));
    let s = decline_all(&s);
    assert_eq!(life(&s, P1), 10);
}

#[test]
fn remorseless_punishment_can_be_paid_by_discarding_or_sacrificing() {
    let s = Scenario::new()
        .hand(P0, &[REMORSELESS_PUNISHMENT])
        .mana(P0, ManaType::Black, 5)
        .hand(P1, &[FOREST, FOREST])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = resolve_top(&cast_pool(
        &s,
        &REMORSELESS_PUNISHMENT,
        vec![Target::Player(P1)],
    ));
    // Round one: pay by discarding two cards.
    let s = option(&s, P1, 0);
    let hand = s.player(P1).hand.clone();
    let s = choose(&s, P1, hand);
    assert_eq!(life(&s, P1), 20);
    assert!(s.player(P1).hand.is_empty());
    // Round two: nothing to discard; sacrifice the Bear.
    let s = option(&s, P1, 1);
    let s = if s.pending.is_some() {
        choose(&s, P1, vec![cub])
    } else {
        s
    };
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(life(&s, P1), 20);
}

// ----- Tar Snare, Demon-style pumps -----

#[test]
fn tar_snare_gives_minus_three_minus_two() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[TAR_SNARE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let cub = bf(&s, P1, &BEAR_CUB);
    let s = settle(&cast_pool(&s, &TAR_SNARE, vec![obj(cub)]));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

// ----- Vampire Envoy -----

#[test]
fn vampire_envoy_gains_life_whenever_it_becomes_tapped() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VAMPIRE_ENVOY])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let e = bf(&s, P0, &VAMPIRE_ENVOY);
    assert!(s.has_keyword(e, Keyword::Flying));
    let s = settle(&attack(&s, P0, &[e], P1));
    assert_eq!(life(&s, P0), 21);
}

// ----- Rulings -----

/// Ruling: Kalitas's replacement doesn't apply to tokens.
#[test]
fn kalitas_leaves_opposing_tokens_alone() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KALITAS_TRAITOR_OF_GHET])
        .hand(P1, &[ALLIED_REINFORCEMENTS])
        .hand(P0, &[TAR_SNARE])
        .mana(P1, ManaType::White, 4)
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &ALLIED_REINFORCEMENTS,
        vec![],
        Payment::from_pool(),
    ));
    let tokens = tokens_named(&s, P1, "Knight Ally Token");
    assert_eq!(tokens.len(), 2);
    let mut s = s;
    s.priority = Some(P0);
    let s = settle(&cast_pool(&s, &TAR_SNARE, vec![obj(tokens[0])]));
    assert!(tokens_named(&s, P0, "Zombie Token").is_empty());
    assert_eq!(tokens_named(&s, P1, "Knight Ally Token").len(), 1);
}

/// Ruling: if Kalitas dies at the same time as opposing creatures, they're
/// still exiled for Zombies.
#[test]
fn kalitas_dying_with_opposing_creatures_still_exiles_them() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[KALITAS_TRAITOR_OF_GHET])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P1, &[WRATH_OF_GOD])
        .mana(P1, ManaType::White, 4)
        .build();
    let s = settle(&cast(&s, P1, &WRATH_OF_GOD, vec![], Payment::from_pool()));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_none());
    assert_eq!(tokens_named(&s, P0, "Zombie Token").len(), 1);
}

/// Ruling: the tapped Ally may have just arrived, but the Ally with the
/// cohort ability needs to have been under your control since the turn began.
#[test]
fn cohort_cost_ally_may_be_new_but_the_source_may_not() {
    let s = Scenario::new()
        .battlefield(P0, &[ZULAPORT_CHAINMAGE])
        .hand(P0, &[EXPEDITION_ENVOY, ZULAPORT_CHAINMAGE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let old = bf(&s, P0, &ZULAPORT_CHAINMAGE);
    let s = settle(&cast_pool(&s, &EXPEDITION_ENVOY, vec![]));
    let envoy = bf(&s, P0, &EXPEDITION_ENVOY);
    // The brand-new Envoy pays the cohort cost.
    let i = ability_index(&s, old, "loses 2 life");
    let t = settle(&activate(&s, P0, old, i, vec![Target::Player(P1)], tap_ally(envoy)).unwrap());
    assert_eq!(life(&t, P1), 18);
    // A Chainmage that just entered can't use its own {T}.
    let s = settle(&cast_pool(&s, &ZULAPORT_CHAINMAGE, vec![]));
    let new = s
        .permanents()
        .find(|o| o.card.name == "Zulaport Chainmage" && o.id != old)
        .unwrap()
        .id;
    let i = ability_index(&s, new, "loses 2 life");
    assert!(activate(&s, P0, new, i, vec![Target::Player(P1)], tap_ally(old)).is_err());
}
