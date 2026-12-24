//! Behaviour tests for the multicolored Fate Reforged (FRF) cards: each test
//! casts, activates, triggers or attacks with the card and checks the
//! result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// P0 controls a Hill Giant (3/3) and Savannah Lions (2/1): bolster puts
/// its counters on the Lions, the least toughness.
fn bolster_board() -> Scenario {
    Scenario::new()
        .battlefield(P0, &[HILL_GIANT, SAVANNAH_LIONS])
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
}

/// The +1/+1 counters on P0's Savannah Lions and Hill Giant.
fn bolstered(s: &GameState) -> (u32, u32) {
    let count = |card: &OracleId| {
        let id = s.find_on_battlefield(P0, card).unwrap();
        s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
    };
    (count(&SAVANNAH_LIONS), count(&HILL_GIANT))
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

/// Dromoka, the Eternal: "Flying. Whenever a Dragon you control attacks,
/// bolster 2."
#[test]
fn dromoka_the_eternal_bolsters_when_a_dragon_attacks() {
    let s = bolster_board()
        .battlefield(P0, &[DROMOKA_THE_ETERNAL])
        .build();
    let dromoka = s.find_on_battlefield(P0, &DROMOKA_THE_ETERNAL).unwrap();
    assert!(s.has_keyword(dromoka, Keyword::Flying));
    let s = attack_with(&s, dromoka);
    assert_eq!(bolstered(&s), (2, 0));
}

/// Kolaghan, the Storm's Fury: "Flying. Whenever a Dragon you control
/// attacks, creatures you control get +1/+0 until end of turn. Dash
/// {3}{B}{R}."
#[test]
fn kolaghan_the_storms_fury_pumps_the_team_and_dashes() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[KOLAGHAN_THE_STORMS_FURY])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .library(P0, &[FOREST; 5])
        .library(P1, &[FOREST; 5])
        .build();
    let card = s.find_in_hand(P0, &KOLAGHAN_THE_STORMS_FURY).unwrap();
    let dash = Payment {
        alternative: Some(AlternativeCost::Dash),
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], dash).unwrap());
    let kolaghan = s
        .find_on_battlefield(P0, &KOLAGHAN_THE_STORMS_FURY)
        .unwrap();
    assert!(s.has_keyword(kolaghan, Keyword::Haste));
    let s = attack_with(&s, kolaghan);
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(kolaghan), Some(5));
    let s = through_end_step(&s);
    assert!(s.find_in_hand(P0, &KOLAGHAN_THE_STORMS_FURY).is_some());
}

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn on_bf(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn life(s: &GameState, p: PlayerId) -> i32 {
    s.player(p).life
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Atarka, World Render: flying, trample; a Dragon you control gains double
/// strike when it attacks (including Atarka herself).
#[test]
fn atarka_world_render_gives_attacking_dragons_double_strike() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[ATARKA_WORLD_RENDER, GRIZZLY_BEARS, SCION_OF_UGIN])
        .unknown_library(P1, 3)
        .build();
    let atarka = bf(&s, P0, &ATARKA_WORLD_RENDER);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(atarka, Keyword::Flying) && s.has_keyword(atarka, Keyword::Trample));
    assert_eq!((s.power(atarka), s.toughness(atarka)), (Some(6), Some(4)));
    let scion = bf(&s, P0, &SCION_OF_UGIN);
    let s = attack(&s, P0, &[atarka, bears, scion], P1);
    let s = settle(&s);
    assert!(s.has_keyword(atarka, Keyword::DoubleStrike));
    assert!(s.has_keyword(scion, Keyword::DoubleStrike), "a Dragon too");
    assert!(!s.has_keyword(bears, Keyword::DoubleStrike));
}

/// Cunning Strike: 2 damage to a creature and 2 to a player or planeswalker,
/// then draw; both targets are required.
#[test]
fn cunning_strike_hits_both_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[CUNNING_STRIKE])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .unknown_library(P0, 3)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(
        try_cast(
            &s,
            P0,
            &CUNNING_STRIKE,
            vec![obj(angel)],
            Payment::from_pool()
        )
        .is_err(),
        "both targets are required"
    );
    let s = settle(&cast(
        &s,
        P0,
        &CUNNING_STRIKE,
        vec![obj(angel), Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2);
    assert_eq!(life(&s, P1), 18);
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Ethereal Ambush: manifest the top two cards, one at a time; instants and
/// sorceries stay face down for good, a creature card can be turned up.
#[test]
fn ethereal_ambush_manifests_two_cards() {
    let s = Scenario::new()
        .hand(P0, &[ETHEREAL_AMBUSH])
        .library(P0, &[GRIZZLY_BEARS, SHOCK, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &ETHEREAL_AMBUSH,
        vec![],
        Payment::from_pool(),
    ));
    let down: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.controller == P0 && o.face_down)
        .map(|o| o.id)
        .collect();
    assert_eq!(down.len(), 2);
    for id in &down {
        assert_eq!((s.power(*id), s.toughness(*id)), (Some(2), Some(2)));
    }
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Grim Contest: each creature deals damage equal to its toughness to the
/// other; both targets are chosen (ruling: an illegal one ends it).
#[test]
fn grim_contest_deals_toughness_damage_both_ways() {
    let s = Scenario::new()
        .hand(P0, &[GRIM_CONTEST])
        .battlefield(P0, &[SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = settle(&cast(
        &s,
        P0,
        &GRIM_CONTEST,
        vec![obj(angel), obj(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(angel).unwrap().damage, 2, "the Bears' toughness");
    assert!(!on_bf(&s, P1, &GRIZZLY_BEARS), "the Angel's toughness is 4");
    // Two of your own creatures aren't legal.
    let s = Scenario::new()
        .hand(P0, &[GRIM_CONTEST])
        .battlefield(P0, &[SERRA_ANGEL, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let angel = bf(&s, P0, &SERRA_ANGEL);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(
        try_cast(
            &s,
            P0,
            &GRIM_CONTEST,
            vec![obj(angel), obj(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Harsh Sustenance: X damage to any target and X life, X the creatures you
/// control.
#[test]
fn harsh_sustenance_scales_with_your_creatures() {
    let s = Scenario::new()
        .hand(P0, &[HARSH_SUSTENANCE])
        .battlefield(P0, &[GRIZZLY_BEARS, BEAR_CUB, SERRA_ANGEL])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &HARSH_SUSTENANCE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    assert_eq!((life(&s, P1), life(&s, P0)), (17, 23));
}

/// Ojutai, Soul of Winter: a Dragon's attack taps a nonland permanent an
/// opponent controls, which doesn't untap during its controller's next untap
/// step.
#[test]
fn ojutai_soul_of_winter_freezes_a_permanent() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[OJUTAI_SOUL_OF_WINTER])
        .battlefield(P1, &[GRIZZLY_BEARS, FOREST])
        .unknown_library(P0, 10)
        .unknown_library(P1, 10)
        .build();
    let ojutai = bf(&s, P0, &OJUTAI_SOUL_OF_WINTER);
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let forest = bf(&s, P1, &FOREST);
    let s = attack(&s, P0, &[ojutai], P1);
    // A land isn't a legal target.
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![obj(forest)]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = settle(&choose_targets(&s, P0, vec![obj(bears)]));
    assert!(s.object(bears).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 2 && s.turn.step == Step::Draw && s.priority.is_some()
    });
    assert!(
        s.object(bears).unwrap().tapped,
        "stays tapped through the untap step"
    );
}

/// Silumgar, the Drifting Death: attacking Dragons shrink the defender's
/// creatures by 1 per Dragon (relative to each attacker).
#[test]
fn silumgar_the_drifting_death_shrinks_defenders_creatures() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SILUMGAR_THE_DRIFTING_DEATH, SCION_OF_UGIN])
        .battlefield(P1, &[SERRA_ANGEL])
        .unknown_library(P1, 3)
        .build();
    let silumgar = bf(&s, P0, &SILUMGAR_THE_DRIFTING_DEATH);
    let scion = bf(&s, P0, &SCION_OF_UGIN);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    assert!(s.has_keyword(silumgar, Keyword::Hexproof));
    let s = attack(&s, P0, &[silumgar, scion], P1);
    let s = settle(&s);
    assert_eq!(
        (s.power(angel), s.toughness(angel)),
        (Some(2), Some(2)),
        "-1/-1 for each of the two attacking Dragons"
    );
    // Your own creatures aren't shrunk.
    assert_eq!(s.toughness(silumgar), Some(7));
}

/// War Flare: +2/+1 and untap, for the creatures you control now only.
#[test]
fn war_flare_pumps_and_untaps_current_creatures() {
    let s = Scenario::new()
        .hand(P0, &[WAR_FLARE])
        .battlefield_tapped(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = settle(&cast(&s, P0, &WAR_FLARE, vec![], Payment::from_pool()));
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    assert!(!s.object(bears).unwrap().tapped);
}
