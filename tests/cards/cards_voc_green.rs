//! Crimson Vow Commander (VOC): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Resolves the stack until a decision is pending or it's empty.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// `player`'s tokens of that name.
fn tokens(s: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == player && o.card.is_token && o.card.name == name)
        .map(|o| o.id)
        .collect()
}

/// `card` (a soulbond creature) from the position `base`: Grizzly Bears is
/// cast and paired with it (702.95a). The state, the soulbond creature and
/// the Bears.
fn paired(base: Scenario, card: OracleId) -> (GameState, ObjectId, ObjectId) {
    let s = base
        .battlefield(P0, std::slice::from_ref(&card))
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    let s = option(&resolve_top(&s), P0, 1);
    let (me, bears) = (bf(&s, P0, &card), bf(&s, P0, &GRIZZLY_BEARS));
    assert_eq!(s.object(me).unwrap().paired.map(|p| p.with), Some(bears));
    (s, me, bears)
}

/// Hollowhenge Overlord: at your upkeep, a Wolf for each Wolf or Werewolf
/// you control (one that's both counts once), not the opponent's.
#[test]
fn hollowhenge_overlord_makes_wolves() {
    let both = CardDefinition::creature(
        OracleId::new("test-wolf-werewolf"),
        "Both",
        "{G}",
        &["Wolf", "Werewolf"],
        1,
        1,
    );
    let base = Scenario::new()
        .battlefield(P0, &[HOLLOWHENGE_OVERLORD, GRIZZLY_BEARS])
        .permanent(P0, both)
        .battlefield(P1, &[HOLLOWHENGE_OVERLORD]);
    let s = at_upkeep_of(base, P0);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    let wolves = tokens(&s, P0, "Wolf Token");
    assert_eq!(wolves.len(), 2);
    assert_eq!(pt(&s, wolves[0]), (2, 2));
}

/// Hollowhenge Overlord has flash.
#[test]
fn hollowhenge_overlord_has_flash() {
    let s = pool_for(Scenario::new().active_player(P1), P0, "{4}{G}{G}")
        .hand(P0, &[HOLLOWHENGE_OVERLORD])
        .build();
    let s = act(&s, GameAction::pass(P1));
    let s = play(&s, P0, &HOLLOWHENGE_OVERLORD, vec![]);
    bf(&s, P0, &HOLLOWHENGE_OVERLORD);
}

/// Thundering Mightmare: paired, each of the two gets a +1/+1 counter when an
/// opponent casts a spell, not when you do.
#[test]
fn thundering_mightmare_pair_grows_on_opposing_spells() {
    let base = Scenario::new()
        .hand(P0, &[SHOCK])
        .hand(P1, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1);
    let (s, me, bears) = paired(base, THUNDERING_MIGHTMARE);
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "your own spell");
    let s = act(&s, GameAction::pass(P0));
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 4);
    let s = settle(&s);
    assert_eq!((pt(&s, me), pt(&s, bears)), ((4, 4), (3, 3)));
}
