//! Behaviour tests for the Dragons of Tarkir (DTK) lands.

#![allow(dead_code)]

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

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

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn to_attackers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn pool(mut sc: Scenario, p: PlayerId, cost: &str) -> Scenario {
    for part in cost.split('{').skip(1) {
        let sym = part.trim_end_matches('}');
        let (ty, n) = match sym {
            "W" => (ManaType::White, 1),
            "U" => (ManaType::Blue, 1),
            "B" => (ManaType::Black, 1),
            "R" => (ManaType::Red, 1),
            "G" => (ManaType::Green, 1),
            n => (ManaType::Colorless, n.parse().unwrap()),
        };
        sc = sc.mana(p, ty, n);
    }
    sc
}

fn modes_cast(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> GameState {
    let id = s.find_in_hand(P0, card).unwrap();
    act(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
    )
}

fn modes_try(
    s: &GameState,
    card: &OracleId,
    modes: Vec<usize>,
    targets: Vec<Target>,
) -> Result<GameState, InvalidAction> {
    let id = s.find_in_hand(P0, card).unwrap();
    apply(
        s,
        GameAction::cast(P0, id)
            .targets(targets)
            .payment(Payment::from_pool())
            .modes(modes)
            .build(),
        &ApplyFlags::NONE,
    )
}

// ---------------------------------------------------------------------- lands

/// Haven of the Spirit Dragon: colorless mana; any color for Dragon creature
/// spells only; sacrifice to return a Dragon creature card or an Ugin
/// planeswalker card.
#[test]
fn haven_of_the_spirit_dragon_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[HAVEN_OF_THE_SPIRIT_DRAGON])
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let h = bf(&s, P0, &HAVEN_OF_THE_SPIRIT_DRAGON);
    let after = activate(&s, P0, h, 0, vec![], Payment::default()).unwrap();
    assert_eq!(after.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let after = activate_for_mana(&s, P0, h, 1, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&after, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()).is_err(),
        "not for a non-Dragon"
    );
    // The sacrifice ability.
    let s = Scenario::new()
        .battlefield(P0, &[HAVEN_OF_THE_SPIRIT_DRAGON])
        .graveyard(P0, &[SCION_OF_UGIN, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let h = bf(&s, P0, &HAVEN_OF_THE_SPIRIT_DRAGON);
    let scion = s.find_in_graveyard(P0, &SCION_OF_UGIN).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, h, "Return target Dragon");
    assert!(
        activate(&s, P0, h, i, vec![obj(bears)], Payment::from_pool()).is_err(),
        "a non-Dragon creature card"
    );
    let s = resolve_top(&activate(&s, P0, h, i, vec![obj(scion)], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &SCION_OF_UGIN).is_some());
    assert!(!on_bf(&s, P0, &HAVEN_OF_THE_SPIRIT_DRAGON));
}
