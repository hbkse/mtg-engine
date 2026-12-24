//! Behaviour tests for the blue cards of Commander 2016 (C16): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn tokens_of(s: &GameState, player: PlayerId) -> Vec<String> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token)
        .map(|o| s.characteristics(o.id).unwrap().name.clone())
        .collect()
}

fn artisans() -> GameState {
    plenty(Scenario::new(), P1)
        .active_player(P1)
        .battlefield(P0, &[FAERIE_ARTISANS])
        .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, MURDER, RAISE_THE_ALARM])
        .build()
}

/// An artifact copy of each nontoken creature the opponent gets, one at a
/// time.
#[test]
fn faerie_artisans_keeps_only_the_latest_copy() {
    let s = resolve_stack(&play(&artisans(), P1, &GRIZZLY_BEARS, vec![]));
    let names = tokens_of(&s, P0);
    assert_eq!(names.len(), 1);
    assert!(names[0].starts_with("Grizzly Bears"));
    let copy = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let types = s.characteristics(copy).unwrap().types.clone();
    assert!(types.contains(&CardType::Artifact) && types.contains(&CardType::Creature));
    let s = resolve_stack(&play(&s, P1, &HILL_GIANT, vec![]));
    let names = tokens_of(&s, P0);
    assert_eq!(names.len(), 1);
    assert!(names[0].starts_with("Hill Giant"));
    // Tokens aren't copied.
    let s = resolve_stack(&play(&s, P1, &RAISE_THE_ALARM, vec![]));
    assert_eq!(tokens_of(&s, P0).len(), 1);
}

/// Gone before its second trigger resolves, it still makes the new token and
/// exiles the old one.
#[test]
fn faerie_artisans_replaces_the_copy_after_it_died() {
    let s = resolve_stack(&play(&artisans(), P1, &GRIZZLY_BEARS, vec![]));
    let s = play(&s, P1, &HILL_GIANT, vec![]);
    let faerie = Target::Object(bf(&s, P0, &FAERIE_ARTISANS));
    let s = play(&s, P1, &MURDER, vec![faerie]);
    assert!(s.find_on_battlefield(P0, &FAERIE_ARTISANS).is_none());
    assert_eq!(s.stack.len(), 1);
    let names = tokens_of(&resolve_stack(&s), P0);
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].starts_with("Hill Giant"));
}

/// Every kind of counter on each target, whoever controls it; nothing on
/// the others.
#[test]
fn deepglow_skate_doubles_counters_on_its_targets() {
    let charge = CounterKind::Named("charge".into());
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[DEEPGLOW_SKATE])
        .battlefield(P0, &[GRIZZLY_BEARS, AJANI_CALLER_OF_THE_PRIDE, SOL_RING])
        .battlefield(P1, &[HILL_GIANT, SERRA_ANGEL])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &GRIZZLY_BEARS, charge.clone(), 1)
        .counters(P1, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .counters(P1, &SERRA_ANGEL, CounterKind::PlusOnePlusOne, 1)
        .build();
    let ids = [
        bf(&s, P0, &GRIZZLY_BEARS),
        bf(&s, P0, &AJANI_CALLER_OF_THE_PRIDE),
        bf(&s, P1, &HILL_GIANT),
        bf(&s, P0, &SOL_RING),
        bf(&s, P1, &SERRA_ANGEL),
    ];
    let n = |s: &GameState, id: ObjectId, kind: &CounterKind| s.object(id).unwrap().counter(kind);
    let loyalty = n(&s, ids[1], &CounterKind::Loyalty);
    let s = play(&s, P0, &DEEPGLOW_SKATE, vec![]);
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(n(&none, ids[0], &CounterKind::PlusOnePlusOne), 2);
    let targets = ids[..4].iter().map(|id| Target::Object(*id)).collect();
    let s = resolve_top(&choose_targets(&s, P0, targets));
    assert_eq!(n(&s, ids[0], &CounterKind::PlusOnePlusOne), 4);
    assert_eq!(n(&s, ids[0], &charge), 2);
    assert_eq!(n(&s, ids[1], &CounterKind::Loyalty), 2 * loyalty);
    assert_eq!(n(&s, ids[2], &CounterKind::PlusOnePlusOne), 2);
    assert_eq!(n(&s, ids[4], &CounterKind::PlusOnePlusOne), 1);
}

/// You keep the Equipment, on a Germ that lives only if the Equipment gives
/// it toughness.
#[test]
fn grip_of_phyresis_takes_an_equipment_for_a_germ() {
    let with = |equipment: &OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[GRIP_OF_PHYRESIS])
            .battlefield(P1, &[HILL_GIANT])
            .attached(P1, equipment, P1, &HILL_GIANT)
            .build();
        let taken = Target::Object(bf(&s, P1, equipment));
        let s = play(&s, P0, &GRIP_OF_PHYRESIS, vec![taken]);
        bf(&s, P0, equipment);
        assert_eq!(pt(&s, bf(&s, P1, &HILL_GIANT)), (3, 3));
        s.creatures_controlled_by(P0).first().map(|g| pt(&s, *g))
    };
    assert_eq!(with(&SHORT_SWORD), Some((1, 1)));
    assert_eq!(with(&BONESPLITTER), None);
}

/// The opponent picks one of the revealed nonland cards for your hand; the
/// other nine go to the bottom.
#[test]
fn manifold_insights_lets_the_opponent_choose() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MANIFOLD_INSIGHTS])
        .library(P0, &[SHOCK, FOREST, SERRA_ANGEL])
        .library(P0, &[FOREST; 7])
        .library(P0, &[SOL_RING])
        .build();
    let s = play(&s, P0, &MANIFOLD_INSIGHTS, vec![]);
    let land = GameAction::ChooseObjects {
        player: P1,
        objects: vec![find_in_library(&s, P0, &FOREST).unwrap()],
    };
    assert!(apply(&s, land, &ApplyFlags::NONE).is_err());
    let none = GameAction::ChooseObjects {
        player: P1,
        objects: vec![],
    };
    assert!(apply(&s, none, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P1, vec![find_in_library(&s, P0, &SHOCK).unwrap()]);
    assert!(s.find_in_hand(P0, &SHOCK).is_some());
    assert_eq!(s.player(P0).hand.len(), 1);
    let library = &s.player(P0).library;
    assert_eq!(library.len(), 10);
    assert_eq!(library[0], find_in_library(&s, P0, &SOL_RING).unwrap());
}

/// Nothing but lands: none goes to your hand.
#[test]
fn manifold_insights_with_only_lands() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MANIFOLD_INSIGHTS])
        .library(P0, &[FOREST; 4])
        .build();
    let s = play(&s, P0, &MANIFOLD_INSIGHTS, vec![]);
    assert!(s.pending.is_none());
    assert_eq!(
        (s.player(P0).hand.len(), s.player(P0).library.len()),
        (0, 4)
    );
}

#[test]
fn coastal_breach_returns_nonland_permanents() {
    let with = |generic: u32| {
        let s = Scenario::new()
            .hand(P0, &[COASTAL_BREACH])
            .battlefield(P0, &[GRIZZLY_BEARS, FOREST])
            .battlefield(P1, &[HILL_GIANT, SOL_RING])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Colorless, generic)
            .build();
        try_cast(&s, P0, &COASTAL_BREACH, vec![], Payment::from_pool())
    };
    assert!(with(4).is_err());
    let s = resolve_top(&with(5).unwrap());
    assert_eq!(s.permanents().count(), 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P1).hand.len(), 2);
}
