//! Behaviour tests for the blue Modern Horizons 3 Commander (M3C) cards: each
//! test puts the card in a position and checks it does what its oracle text
//! says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Copy Land -------------------------------------------------------------

/// "You may have this enchantment enter as a copy of any land on the
/// battlefield, except it's an enchantment in addition to its other types."
#[test]
fn copy_land_copies_a_land_and_stays_an_enchantment() {
    let s = Scenario::new()
        .hand(P0, &[COPY_LAND])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[URZAS_MINE])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = play(&s, P0, &COPY_LAND, vec![]);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let on_bears = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bears],
    };
    assert!(apply(&s, on_bears, &ApplyFlags::NONE).is_err());
    let copied = choose(&s, P0, vec![bf(&s, P1, &URZAS_MINE)]);
    let land = copied
        .characteristics(bf(&copied, P0, &URZAS_MINE))
        .unwrap();
    assert!(land.has_type(CardType::Land) && land.has_type(CardType::Enchantment));
    assert!(land.has_subtype("Mine"));

    let declined = choose(&s, P0, vec![]);
    let alone = declined
        .characteristics(bf(&declined, P0, &COPY_LAND))
        .unwrap();
    assert!(alone.has_type(CardType::Enchantment) && !alone.has_type(CardType::Land));
}

/// The rulings: a copy of a Copy Land that's a copy is what that copied,
/// still an enchantment; "enters tapped" applies.
#[test]
fn copy_land_copies_what_another_copy_land_copied() {
    let s = Scenario::new()
        .hand(P0, &[COPY_LAND, COPY_LAND])
        .battlefield(P1, &[BOROS_GUILDGATE])
        .mana(P0, ManaType::Blue, 6)
        .build();
    let s = play(&s, P0, &COPY_LAND, vec![]);
    let s = choose(&s, P0, vec![bf(&s, P1, &BOROS_GUILDGATE)]);
    let first = bf(&s, P0, &BOROS_GUILDGATE);
    assert!(s.object(first).unwrap().tapped);
    let s = play(&s, P0, &COPY_LAND, vec![]);
    let s = choose(&s, P0, vec![first]);
    let copies: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0)
        .map(|o| o.id)
        .collect();
    assert_eq!(copies.len(), 2);
    for id in copies {
        let c = s.characteristics(id).unwrap();
        assert_eq!(c.name, "Boros Guildgate");
        assert!(c.has_type(CardType::Enchantment) && c.has_subtype("Gate"));
    }
}

// ----- Wonderscape Sage ------------------------------------------------------

/// Wonderscape Sage's ability, returning `land`, up to its resolution.
fn wonderscape_sage(land: &OracleId) -> GameState {
    let s = Scenario::new()
        .battlefield(P0, &[WONDERSCAPE_SAGE, land.clone()])
        .hand(P0, &[HILL_GIANT])
        .library(P0, &[LIGHTNING_BOLT, SHOCK])
        .build();
    let returned = Payment {
        additional: vec![AdditionalCost::Return(bf(&s, P0, land))],
        ..Payment::default()
    };
    let sage = bf(&s, P0, &WONDERSCAPE_SAGE);
    assert!(s.has_keyword(sage, Keyword::Flying));
    let i = ability_index(&s, sage, "Return a land");
    assert!(activate(&s, P0, sage, i, vec![], Payment::default()).is_err());
    let s = activate(&s, P0, sage, i, vec![], returned).unwrap();
    assert!(s.find_in_hand(P0, land).is_some());
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    s
}

/// "Draw a card. Then discard a card unless that land had a nonbasic land
/// type." A Forest had only a basic one; Mutavault is a nonbasic land with
/// none.
#[test]
fn wonderscape_sage_discards_without_a_nonbasic_land_type() {
    for land in [&FOREST, &MUTAVAULT] {
        let s = wonderscape_sage(land);
        let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
        let s = choose(&s, P0, vec![giant]);
        assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some());
        assert_eq!(s.player(P0).hand.len(), 2);
    }
}

#[test]
fn wonderscape_sage_keeps_its_cards_for_a_nonbasic_land_type() {
    for land in [&BOROS_GUILDGATE, &DESERT, &URZAS_MINE] {
        let s = wonderscape_sage(land);
        assert!(s.pending.is_none());
        assert_eq!(s.player(P0).hand.len(), 3);
    }
}

/// The ruling: the land as it last existed on the battlefield. A Copy Land
/// that was a copy of Urza's Mine had the types Urza's and Mine.
#[test]
fn wonderscape_sage_looks_at_the_land_as_it_was() {
    let s = Scenario::new()
        .battlefield(P0, &[WONDERSCAPE_SAGE, URZAS_MINE])
        .hand(P0, &[COPY_LAND])
        .mana(P0, ManaType::Blue, 3)
        .library(P0, &[LIGHTNING_BOLT])
        .build();
    let mine = bf(&s, P0, &URZAS_MINE);
    let s = play(&s, P0, &COPY_LAND, vec![]);
    let s = choose(&s, P0, vec![mine]);
    let copy = s
        .permanents()
        .find(|o| o.card.name == "Urza's Mine" && o.id != mine)
        .unwrap()
        .id;
    let sage = bf(&s, P0, &WONDERSCAPE_SAGE);
    let returned = Payment {
        additional: vec![AdditionalCost::Return(copy)],
        ..Payment::default()
    };
    let i = ability_index(&s, sage, "Return a land");
    let s = resolve_top(&activate(&s, P0, sage, i, vec![], returned).unwrap());
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &COPY_LAND).is_some());
    assert_eq!(s.player(P0).hand.len(), 2);
}

// ----- March from Velis Vel --------------------------------------------------

/// "Choose a nonbasic land type. Each land you control of that type becomes
/// a copy of target creature you control until end of turn and gains haste
/// until end of turn."
#[test]
fn march_from_velis_vel_turns_the_lands_of_a_type_into_the_creature() {
    let s = Scenario::new()
        .hand(P0, &[MARCH_FROM_VELIS_VEL])
        .battlefield(P0, &[HILL_GIANT, BOROS_GUILDGATE, BOROS_GUILDGATE, FOREST])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .battlefield(P1, &[BOROS_GUILDGATE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Blue, 3)
        .unknown_library(P1, 3)
        .build();
    let theirs = vec![Target::Object(bf(&s, P1, &GRIZZLY_BEARS))];
    let refused = try_cast(&s, P0, &MARCH_FROM_VELIS_VEL, theirs, Payment::from_pool());
    assert!(refused.is_err());
    let giant = bf(&s, P0, &HILL_GIANT);
    let s = play(&s, P0, &MARCH_FROM_VELIS_VEL, vec![Target::Object(giant)]);
    let basic = GameAction::ChooseName {
        player: P0,
        name: "Forest".into(),
    };
    assert!(apply(&s, basic, &ApplyFlags::NONE).is_err());
    let gates: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Boros Guildgate")
        .map(|o| o.id)
        .collect();
    let s = name(&s, P0, "Gate");
    assert_eq!(gates.len(), 2);
    for gate in &gates {
        let c = s.characteristics(*gate).unwrap();
        assert_eq!(c.name, "Hill Giant");
        assert!(!c.has_type(CardType::Land));
        assert_eq!(pt(&s, *gate), (3, 3));
        assert!(s.has_keyword(*gate, Keyword::Haste));
    }
    assert!(!s.has_keyword(giant, Keyword::Haste));
    bf(&s, P0, &FOREST);
    bf(&s, P1, &BOROS_GUILDGATE);
    let s = attack(&to_declare_attackers(&s), P0, &gates, P1);
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!(s.player(P1).life, 14);
    for gate in gates {
        assert_eq!(s.characteristics(gate).unwrap().name, "Boros Guildgate");
        assert!(!s.has_keyword(gate, Keyword::Haste));
    }
}

/// Flashback {4}{U}: from the graveyard, then exiled.
#[test]
fn march_from_velis_vel_has_flashback() {
    let s = Scenario::new()
        .graveyard(P0, &[MARCH_FROM_VELIS_VEL])
        .battlefield(P0, &[HILL_GIANT, DESERT])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let card = s.find_in_graveyard(P0, &MARCH_FROM_VELIS_VEL).unwrap();
    let giant = vec![Target::Object(bf(&s, P0, &HILL_GIANT))];
    let desert = bf(&s, P0, &DESERT);
    let flashback = Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, giant, flashback).unwrap());
    let s = name(&s, P0, "Desert");
    assert_eq!(pt(&s, desert), (3, 3));
    exiled(&s, &MARCH_FROM_VELIS_VEL);
}

// ----- Aurora Shifter --------------------------------------------------------

/// "Whenever this creature deals combat damage to a player, you get that
/// many {E}."
#[test]
fn aurora_shifter_gets_energy_for_combat_damage() {
    let s = Scenario::new().battlefield(P0, &[AURORA_SHIFTER]).build();
    let s = to_declare_attackers(&s);
    let s = resolve_top(&hit_unblocked(&s, bf(&s, P0, &AURORA_SHIFTER)));
    assert_eq!(s.player(P0).energy(), 1);
}

/// P0's Aurora Shifter, Hill Giant and Craw Wurm, `energy` {E}, at the
/// choice to pay {E}{E} at the beginning of combat.
fn aurora_shifter_may_pay(energy: u32) -> GameState {
    let mut s = Scenario::new()
        .battlefield(P0, &[AURORA_SHIFTER, HILL_GIANT, CRAW_WURM])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    s.player_mut(P0).set_energy(energy);
    resolve_top(&advance_until(&s, |s| !s.stack.is_empty()))
}

/// The rulings: the target is chosen once {E}{E} is paid, for the reflexive
/// ability; the copy has both of the Shifter's abilities, so it can become
/// a copy of something else the next turn.
#[test]
fn aurora_shifter_becomes_a_copy_that_keeps_both_abilities() {
    let s = aurora_shifter_may_pay(4);
    let [shifter, giant, wurm] = [AURORA_SHIFTER, HILL_GIANT, CRAW_WURM].map(|c| bf(&s, P0, &c));
    let s = option(&s, P0, 0);
    assert_eq!(s.player(P0).energy(), 2);
    for wrong in [shifter, bf(&s, P1, &GRIZZLY_BEARS)] {
        let targets = vec![Target::Object(wrong)];
        let a = GameAction::ChooseTargets {
            player: P0,
            targets,
        };
        assert!(apply(&s, a, &ApplyFlags::NONE).is_err());
    }
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(s.characteristics(shifter).unwrap().name, "Hill Giant");
    assert_eq!(pt(&s, shifter), (3, 3));
    // It attacks as a Hill Giant: 3 damage, {E}{E}{E}.
    let s = resolve_top(&hit_unblocked(&s, shifter));
    assert_eq!(s.player(P0).energy(), 5);

    // P0's next turn: still a copy, with the ability.
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    assert_eq!(s.characteristics(shifter).unwrap().name, "Hill Giant");
    let s = option(&resolve_top(&s), P0, 0);
    assert_eq!(s.player(P0).energy(), 3);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(wurm)]));
    assert_eq!(s.characteristics(shifter).unwrap().name, "Craw Wurm");
    let abilities = s.abilities_of(shifter);
    assert_eq!(abilities.len(), 2, "{abilities:?}");
}

/// Declined, or without {E}{E}, nothing happens.
#[test]
fn aurora_shifter_stays_itself_unpaid() {
    let s = option(&aurora_shifter_may_pay(2), P0, 1);
    assert_eq!(s.player(P0).energy(), 2);
    assert!(s.pending.is_none() && s.stack.is_empty());
    bf(&s, P0, &AURORA_SHIFTER);
    let s = aurora_shifter_may_pay(1);
    assert_eq!(s.player(P0).energy(), 1);
    assert!(s.pending.is_none());
}

// ----- Benthic Anomaly -------------------------------------------------------

/// P0 casts Benthic Anomaly and its trigger resolves, choosing P1's `card`
/// (with a +1/+1 counter): the token.
fn benthic_token(card: &OracleId) -> (GameState, Option<ObjectId>) {
    let s = Scenario::new()
        .hand(P0, &[BENTHIC_ANOMALY])
        .battlefield(P0, &[CRAW_WURM])
        .battlefield(P1, &[card.clone(), SAVANNAH_LIONS])
        .counters(P1, card, CounterKind::PlusOnePlusOne, 1)
        .graveyard(P1, &[SHOCK])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BENTHIC_ANOMALY,
        vec![],
        Payment::from_pool(),
    ));
    let wurm = GameAction::ChooseObjects {
        player: P0,
        objects: vec![bf(&s, P0, &CRAW_WURM)],
    };
    assert!(apply(&s, wurm, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![bf(&s, P1, card)]);
    let token = s
        .permanents()
        .find(|o| o.controller == P0 && o.card.is_token)
        .map(|o| o.id);
    assert_eq!(s.stack.len(), 1, "the Anomaly is still to resolve");
    (s, token)
}

/// The rulings: a copy with the chosen creature's power and toughness as
/// they are, colorless, and an Eldrazi creature instead of its other types.
#[test]
fn benthic_anomaly_copies_a_creature_as_a_colorless_eldrazi() {
    let (s, token) = benthic_token(&HILL_GIANT);
    let token = token.unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(pt(&s, token), (4, 4));
    assert!(s.object(token).unwrap().counters.is_empty());
    assert!(c.colors.is_empty());
    assert!(c.has_subtype("Eldrazi") && !c.has_subtype("Giant"));

    let (s, token) = benthic_token(&ORNITHOPTER);
    let token = token.unwrap();
    let c = s.characteristics(token).unwrap();
    assert_eq!(pt(&s, token), (1, 3));
    assert!(c.has_type(CardType::Creature) && !c.has_type(CardType::Artifact));
    assert!(s.has_keyword(token, Keyword::Flying));

    // Rule 707.9d: Tarmogoyf's own power isn't copied: 1/2 (Shock), and a
    // counter.
    let (s, token) = benthic_token(&TARMOGOYF);
    assert_eq!(pt(&s, token.unwrap()), (2, 3));
}

/// The ruling: "instead of its other types and subtypes": a copied artifact
/// creature Equipment isn't an Equipment.
#[test]
fn benthic_anomaly_drops_the_subtypes_of_the_types_it_drops() {
    let (s, token) = benthic_token(&CHAINFLAIL_CENTIPEDE);
    let c = s.characteristics(token.unwrap()).unwrap();
    assert_eq!(c.subtypes, vec!["Eldrazi".to_string()]);
}

/// With no creature to choose, no token.
#[test]
fn benthic_anomaly_needs_an_opponents_creature() {
    let s = Scenario::new()
        .hand(P0, &[BENTHIC_ANOMALY])
        .battlefield(P0, &[CRAW_WURM])
        .mana(P0, ManaType::Blue, 7)
        .build();
    let s = cast(&s, P0, &BENTHIC_ANOMALY, vec![], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
}
