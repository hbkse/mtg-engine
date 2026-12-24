//! Homelands (HML): lands cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// `player`'s permanent of this card.
fn on(s: &GameState, player: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(player, card)
        .unwrap_or_else(|| panic!("{card} isn't {player}'s"))
}

/// The Homelands lands: {C} for nothing, one color for {1}, either of two
/// others for {2}.
#[test]
fn castle_sengir_filters_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[CASTLE_SENGIR])
        .mana(P0, ManaType::Green, 2)
        .build();
    let castle = on(&s, P0, &CASTLE_SENGIR);
    let get = |i, n: usize, mana| {
        let paid = Payment::from_pool().with_pool((0..n).collect());
        let s = activate_for_mana(&s, P0, castle, i, paid.clone(), mana)
            .or_else(|_| activate(&s, P0, castle, i, vec![], paid))
            .unwrap();
        let pool = &s.player(P0).mana_pool;
        (pool.get(mana), pool.total())
    };
    assert_eq!(get(0, 0, ManaType::Colorless), (1, 3));
    assert_eq!(get(1, 1, ManaType::Black), (1, 2));
    assert_eq!(get(2, 2, ManaType::Blue), (1, 1));
    assert_eq!(get(2, 2, ManaType::Red), (1, 1));
}
